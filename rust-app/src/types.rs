// src/types.rs — 共用型別
use crate::srs::SrsState;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Grammar {
    pub id: u32,
    pub title: String,
    pub meaning: String,
    pub connect: String,
    pub example: String,
    pub translation: String,
    pub trap: String,
    pub cat: String,
    pub kana: String,
    pub romaji: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Vocab {
    pub cat: String,
    pub kanji: String,
    pub kana: String,
    pub romaji: String,
    pub meaning: String,
    pub example: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Question {
    pub q: String,
    pub options: Vec<String>,
    pub answer: usize,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub grammar: String,
}

/// basics.json: array of objects with { title, rows: [[..row..]] }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BasicTable {
    pub title: String,
    pub rows: Vec<Vec<String>>,
}

/// comparisons.json: array of [a, b, diff]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Comparison(pub String, pub String, pub String);

impl Comparison {
    pub fn a(&self) -> &str { &self.0 }
    pub fn b(&self) -> &str { &self.1 }
    pub fn diff(&self) -> &str { &self.2 }
}

// =====================================================================
// New data shapes for the N5-N2 learning system.
// =====================================================================

/// N1 kanji entry (917 漢字 example set)
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Kanji {
    pub id: u32,
    pub kanji: String,
    pub level: String,
    #[serde(default)]
    pub examples: Vec<String>,
    #[serde(default)]
    pub meaning: String,
}

/// Grammar entry used by N2/N3 暗誦文, N3 文法整理, N4 補充.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct GrammarExt {
    pub id: String,
    pub title: String,
    pub kana: String,
    pub level: String,
    #[serde(default)]
    pub example: String,
    #[serde(default)]
    pub seq: String,
}

/// JLPT mock test question.  Same shape as Question; alias used in mock UI.
pub type MockQuestion = Question;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Progress {
    pub done: Vec<u32>,
    pub fav: Vec<u32>,
    #[serde(default)]
    pub vocab_status: std::collections::HashMap<String, String>,
    pub last_vocab_q: Option<String>,
    #[serde(default)]
    pub quiz_score: (usize, usize),
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_fontsize")]
    pub fontsize: String,
    #[serde(default = "default_true")]
    pub show_furigana: bool,

    // === SRS additions ===
    /// Default algorithm: "fsrs" (default), "sm2", or "leitner".
    #[serde(default = "default_algo")]
    pub srs_algo: String,
    /// Per-card SRS state.  Key is `${category}:${id}` (e.g. "vocab_n2:焦" or "kanji_n1:亜").
    #[serde(default)]
    pub srs_state: std::collections::HashMap<String, SrsState>,
    /// JLPT test target level (e.g. "N2", "N3")
    #[serde(default)]
    pub target_level: String,
    /// Optional JLPT exam date (ISO 8601 YYYY-MM-DD).  Used for countdown.
    #[serde(default)]
    pub exam_date: String,
    /// Consecutive days the user has reviewed at least one card.
    #[serde(default)]
    pub streak: u32,
    /// Last review day (days since epoch) used to detect streak continuation.
    #[serde(default)]
    pub last_review_day: i64,
}

fn default_theme() -> String { "light".into() }
fn default_fontsize() -> String { "md".into() }
fn default_true() -> bool { true }
fn default_algo() -> String { "fsrs".into() }
