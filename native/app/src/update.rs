use eframe::egui;
use serde_json::Value;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

const LATEST_RELEASE: &str = "https://api.github.com/repos/Meralchen/analizez/releases/latest";
const WINDOWS_ASSET: &str = "analizez-windows-x86_64.exe";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
}

pub enum UpdateState {
    Idle,
    Checking,
    Available(UpdateInfo),
    UpToDate,
    Error(String),
}

pub struct UpdateChecker {
    state: UpdateState,
    rx: Option<Receiver<Result<Option<UpdateInfo>, String>>>,
}

impl UpdateChecker {
    pub fn new() -> Self {
        Self {
            state: UpdateState::Idle,
            rx: None,
        }
    }

    pub fn start(&mut self, current: &str, ctx: &egui::Context) {
        if self.rx.is_some() {
            return;
        }
        self.state = UpdateState::Checking;
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let current = current.to_string();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = check(&current);
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }

    pub fn poll(&mut self) {
        let received = match &self.rx {
            Some(rx) => rx.try_recv(),
            None => return,
        };
        match received {
            Ok(Ok(Some(info))) => {
                self.state = UpdateState::Available(info);
                self.rx = None;
            }
            Ok(Ok(None)) => {
                self.state = UpdateState::UpToDate;
                self.rx = None;
            }
            Ok(Err(error)) => {
                self.state = UpdateState::Error(error);
                self.rx = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.state = UpdateState::Error("Die Update-Prüfung wurde beendet.".to_string());
                self.rx = None;
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, current: &str) {
        ui.separator();
        ui.label(
            egui::RichText::new(crate::text::t("APP"))
                .size(10.0)
                .strong(),
        );
        ui.label(tf!("Alpha v{} · nativ", "Alpha v{} · native", current));
        let checking = self.rx.is_some();
        if ui
            .add_enabled(
                !checking,
                egui::Button::new(if checking {
                    crate::text::t("Suche …")
                } else {
                    crate::text::t("Nach Update suchen")
                }),
            )
            .clicked()
        {
            self.start(current, ui.ctx());
        }
        match &self.state {
            UpdateState::Idle => {
                ui.label(
                    egui::RichText::new(crate::text::t("Noch nicht geprüft."))
                        .small()
                        .weak(),
                );
            }
            UpdateState::Checking => {
                ui.label(crate::text::t("Suche nach Update …"));
            }
            UpdateState::UpToDate => {
                ui.label(crate::text::t("Du hast die neueste Version."));
            }
            UpdateState::Available(info) => {
                ui.colored_label(
                    egui::Color32::from_rgb(16, 185, 129),
                    tf!(
                        "Version {} ist verfügbar.",
                        "Version {} is available.",
                        info.version
                    ),
                );
                if ui.button(crate::text::t("Release öffnen")).clicked() {
                    let _ = webbrowser::open(&info.url);
                }
            }
            UpdateState::Error(error) => {
                ui.colored_label(
                    egui::Color32::from_rgb(190, 80, 60),
                    crate::text::error(error),
                );
            }
        }
    }
}

fn check(current: &str) -> Result<Option<UpdateInfo>, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .user_agent(concat!("analizez/", env!("CARGO_PKG_VERSION")))
        .build();

    let response = match agent
        .get(LATEST_RELEASE)
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::Status(404, _)) => {
            return Err("Kein öffentliches Release gefunden. Ist das Repository öffentlich?".into())
        }
        Err(ureq::Error::Status(403, _)) => {
            return Err("GitHub hat die Anfrage begrenzt. Bitte später erneut versuchen.".into())
        }
        Err(ureq::Error::Status(code, _)) => {
            return Err(format!("GitHub antwortet mit Fehler {code}."))
        }
        Err(_) => return Err("Keine Verbindung zu GitHub.".into()),
    };

    let json: Value = response
        .into_json()
        .map_err(|_| "Die GitHub-Antwort war nicht lesbar.".to_string())?;
    let tag = json["tag_name"].as_str().unwrap_or_default();
    let version = tag.trim_start_matches('v').to_string();
    let current =
        alpha_parts(current).ok_or_else(|| "Die eigene Alpha-Version ist ungültig.".to_string())?;
    let latest = match alpha_parts(&version) {
        Some(value) => value,
        None => return Ok(None),
    };
    if latest <= current {
        return Ok(None);
    }

    let url = json["assets"]
        .as_array()
        .and_then(|assets| {
            assets.iter().find(|asset| {
                asset["name"]
                    .as_str()
                    .is_some_and(|name| name == WINDOWS_ASSET)
            })
        })
        .and_then(|asset| asset["browser_download_url"].as_str())
        .map(str::to_string)
        .or_else(|| json["html_url"].as_str().map(str::to_string))
        .ok_or_else(|| "Das neueste Release enthält keine Download-Adresse.".to_string())?;

    Ok(Some(UpdateInfo { version, url }))
}

fn alpha_parts(value: &str) -> Option<(u32, char)> {
    let value = value.strip_prefix('v').unwrap_or(value);
    let (number, letter) = value.split_once('.')?;
    let number = number.parse::<u32>().ok()?;
    let mut chars = letter.chars();
    let letter = chars.next()?;
    if chars.next().is_some() || !letter.is_ascii_lowercase() {
        return None;
    }
    Some((number, letter))
}
