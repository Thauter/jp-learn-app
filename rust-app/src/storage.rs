// src/storage.rs — localStorage helper
use gloo_storage::{LocalStorage, Storage};
use crate::types::Progress;

const KEY: &str = "jlpt_n4_rust_progress_v1";

pub fn load() -> Progress {
    LocalStorage::get::<Progress>(KEY).unwrap_or_default()
}

pub fn save(p: &Progress) {
    let _ = LocalStorage::set(KEY, p);
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            done: vec![],
            fav: vec![],
            vocab_status: Default::default(),
            last_vocab_q: None,
            quiz_score: (0, 0),
            theme: "light".into(),
            fontsize: "md".into(),
            show_furigana: true,
        }
    }
}
