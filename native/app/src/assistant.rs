//! First-start assistant: four short steps, each one skippable.
//!
//! The state is serializable so the app can store it with the normal eframe
//! session. The UI lives in `app.rs`; this module only owns the flow.

use serde::{Deserialize, Serialize};

pub const STEP_COUNT: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assistant {
    pub open: bool,
    pub step: usize,
    pub finished: bool,
    #[serde(default = "default_skipped")]
    pub skipped: Vec<bool>,
}

fn default_skipped() -> Vec<bool> {
    vec![false; STEP_COUNT]
}

impl Default for Assistant {
    fn default() -> Self {
        Self {
            open: true,
            step: 0,
            finished: false,
            skipped: default_skipped(),
        }
    }
}

impl Assistant {
    /// Load from the session. A finished assistant stays closed on the next
    /// start; a fresh installation opens at step 1.
    pub fn from_storage(raw: Option<&str>) -> Self {
        let mut assistant = raw
            .and_then(|text| serde_json::from_str::<Self>(text).ok())
            .unwrap_or_default();
        assistant.step = assistant.step.min(STEP_COUNT - 1);
        if assistant.skipped.len() != STEP_COUNT {
            assistant.skipped = default_skipped();
        }
        if assistant.finished {
            assistant.open = false;
        }
        assistant
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn step_number(&self) -> usize {
        self.step + 1
    }

    /// Skip the current step. The last step finishes the assistant.
    pub fn skip(&mut self) {
        self.skipped[self.step] = true;
        self.next();
    }

    /// Move to the next step, or finish after step 4.
    pub fn next(&mut self) {
        if self.step + 1 >= STEP_COUNT {
            self.finish();
        } else {
            self.step += 1;
        }
    }

    pub fn finish(&mut self) {
        self.finished = true;
        self.open = false;
    }

    /// Open the guide again from the beginning without losing the fact that
    /// the first run is complete.
    pub fn reopen(&mut self) {
        self.open = true;
        self.step = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_start_opens_at_step_one() {
        let assistant = Assistant::from_storage(None);
        assert!(assistant.open);
        assert!(!assistant.finished);
        assert_eq!(assistant.step, 0);
        assert_eq!(assistant.step_number(), 1);
    }

    #[test]
    fn skipping_advances_and_remembers_the_skipped_step() {
        let mut assistant = Assistant::default();
        assistant.skip();
        assert_eq!(assistant.step, 1);
        assert!(assistant.skipped[0]);
        assert!(!assistant.skipped[1]);
        assert!(!assistant.finished);

        let restored = Assistant::from_storage(Some(&assistant.to_json()));
        assert_eq!(restored, assistant);
        assert_eq!(restored.step, 1);
        assert!(restored.skipped[0]);
    }

    #[test]
    fn every_step_can_be_skipped_and_the_last_one_finishes() {
        let mut assistant = Assistant::default();
        for index in 0..STEP_COUNT {
            assert_eq!(assistant.step, index);
            assistant.skip();
        }
        assert!(assistant.finished);
        assert!(!assistant.open);
        assert!(assistant.skipped.iter().all(|value| *value));

        let restored = Assistant::from_storage(Some(&assistant.to_json()));
        assert!(restored.finished);
        assert!(!restored.open);
    }

    #[test]
    fn finishing_after_the_last_step_stays_closed_on_restart() {
        let mut assistant = Assistant::default();
        for _ in 0..STEP_COUNT {
            assistant.next();
        }
        assert!(assistant.finished);
        assert!(!assistant.open);
        let restored = Assistant::from_storage(Some(&assistant.to_json()));
        assert!(!restored.open);
    }

    #[test]
    fn reopen_starts_at_the_first_step() {
        let mut assistant = Assistant::default();
        assistant.finish();
        assistant.reopen();
        assert!(assistant.open);
        assert_eq!(assistant.step, 0);
        assert!(assistant.finished);
    }

    #[test]
    fn invalid_or_short_state_falls_back_safely() {
        let broken = Assistant::from_storage(Some("not json"));
        assert!(broken.open);
        assert_eq!(broken.step, 0);

        let short = Assistant::from_storage(Some(
            r#"{"open":true,"step":9,"finished":false,"skipped":[]}"#,
        ));
        assert_eq!(short.step, STEP_COUNT - 1);
        assert_eq!(short.skipped.len(), STEP_COUNT);
    }
}
