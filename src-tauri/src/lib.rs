mod version;

use serde::Serialize;
use std::time::Duration;
use version::ALPHA_VERSION;

const REPO: &str = "Meralchen/analizez";
const LATEST_RELEASE: &str = "https://api.github.com/repos/Meralchen/analizez/releases/latest";
const WINDOWS_ASSET: &str = "analizez-windows-x86_64.exe";
const MAX_DOWNLOAD: u64 = 200 * 1024 * 1024;

#[derive(Serialize)]
struct AppInfo {
    name: &'static str,
    version: &'static str,
    repo: &'static str,
}

#[derive(Serialize)]
struct UpdateInfo {
    version: String,
    tag: String,
    url: String,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "analizez",
        version: ALPHA_VERSION,
        repo: REPO,
    }
}

#[tauri::command]
fn save_file(name: String, bytes: Vec<u8>) -> Result<String, String> {
    let safe_name = std::path::Path::new(&name)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("analizez-export")
        .to_string();

    let extension = safe_name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    let mut dialog = rfd::FileDialog::new().set_file_name(&safe_name);
    if extension == "png" {
        dialog = dialog.add_filter("PNG-Bild", &["png"]);
    } else if extension == "csv" {
        dialog = dialog.add_filter("CSV-Tabelle", &["csv"]);
    }

    let Some(path) = dialog.save_file() else {
        return Ok(String::new());
    };

    std::fs::write(&path, bytes).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))?;
    Ok(path.to_string_lossy().to_string())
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

#[tauri::command]
fn check_update() -> Result<Option<UpdateInfo>, String> {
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

    let json: serde_json::Value = response
        .into_json()
        .map_err(|_| "Die GitHub-Antwort war nicht lesbar.".to_string())?;

    let tag = json["tag_name"].as_str().unwrap_or_default().to_string();
    let version = tag.trim_start_matches('v').to_string();
    let current = alpha_parts(ALPHA_VERSION)
        .ok_or_else(|| "Die eigene Alpha-Version ist ungültig.".to_string())?;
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
        .map(str::to_string);

    let Some(url) = url else {
        return Err("Das neueste Release enthält keine Windows-Datei.".into());
    };

    Ok(Some(UpdateInfo { version, tag, url }))
}

#[tauri::command]
fn install_update(url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/Meralchen/analizez/releases/download/") {
        return Err("Die Update-Adresse ist nicht erlaubt.".into());
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = url;
        Err("Automatische Updates gibt es nur für die Windows-App.".into())
    }

    #[cfg(target_os = "windows")]
    {
        use std::io::Read;

        let response = ureq::get(&url)
            .set(
                "User-Agent",
                concat!("analizez/", env!("CARGO_PKG_VERSION")),
            )
            .call()
            .map_err(|_| "Der Update-Download ist fehlgeschlagen.".to_string())?;

        let mut bytes = Vec::new();
        response
            .into_reader()
            .take(MAX_DOWNLOAD + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Der Update-Download wurde unterbrochen.".to_string())?;

        if bytes.len() as u64 > MAX_DOWNLOAD {
            return Err("Die Update-Datei ist zu groß.".into());
        }
        if bytes.len() < 1_000_000 || bytes.get(0..2) != Some(b"MZ".as_slice()) {
            return Err("Die heruntergeladene Datei ist keine gültige Windows-App.".into());
        }

        let current = std::env::current_exe()
            .map_err(|_| "Der eigene Programmordner wurde nicht gefunden.".to_string())?;
        let temp = std::env::temp_dir();
        let new_file = temp.join("analizez-update.exe");
        let script = temp.join(format!("analizez-update-{}.ps1", std::process::id()));

        std::fs::write(&new_file, &bytes)
            .map_err(|_| "Die Update-Datei konnte nicht gespeichert werden.".to_string())?;

        let script_body = r#"param([string]$NewFile, [string]$OldFile)
Start-Sleep -Seconds 2
for ($i = 0; $i -lt 30; $i++) {
    try {
        Copy-Item -LiteralPath $NewFile -Destination $OldFile -Force -ErrorAction Stop
        break
    } catch {
        Start-Sleep -Milliseconds 500
    }
}
Start-Process -FilePath $OldFile
Remove-Item -LiteralPath $NewFile -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue
"#;

        std::fs::write(&script, script_body)
            .map_err(|_| "Der Update-Helfer konnte nicht erstellt werden.".to_string())?;

        std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(&script)
            .args(["-NewFile"])
            .arg(&new_file)
            .args(["-OldFile"])
            .arg(&current)
            .spawn()
            .map_err(|_| "Der Update-Helfer konnte nicht gestartet werden.".to_string())?;

        std::process::exit(0)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_info,
            save_file,
            check_update,
            install_update
        ])
        .run(tauri::generate_context!())
        .expect("analizez konnte nicht gestartet werden");
}
