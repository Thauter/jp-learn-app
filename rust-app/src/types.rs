// src/types.rs — 共用型別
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

#[derive(Clone, Debug, Serialize, Deserialize)]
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
}

fn default_theme() -> String { "light".into() }
fn default_fontsize() -> String { "md".into() }
fn default_true() -> bool { true }
