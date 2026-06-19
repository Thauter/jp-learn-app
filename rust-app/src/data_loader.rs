// src/data_loader.rs — async fetch JSON
use crate::types::{BasicTable, Comparison, Grammar, GrammarExt, Kanji, MockQuestion, Question, Vocab};
use gloo_net::http::Request;
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Data {
    pub grammar: Vec<Grammar>,
    pub vocab: Vec<Vocab>,
    pub questions: Vec<Question>,
    pub basics: Vec<BasicTable>,
    pub comparisons: Vec<Comparison>,
    pub furi: HashMap<String, String>,

    // === N5-N2 additions ===
    pub vocab_n4: Vec<Vocab>,
    pub vocab_n2: Vec<Vocab>,
    pub vocab_n1: Vec<Vocab>,
    pub kanji_n1: Vec<Kanji>,
    pub grammar_n2n3: Vec<GrammarExt>,
    pub grammar_n3: Vec<GrammarExt>,
    pub grammar_n4_extra: Vec<GrammarExt>,
    pub mock_questions_n1: Vec<MockQuestion>,
}

async fn fetch_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let r = Request::get(path).send().await.map_err(|e| e.to_string())?;
    let text = r.text().await.map_err(|e| e.to_string())?;
    web_sys::console::log_1(&format!("FETCH {} -> {} bytes", path, text.len()).into());
    serde_json::from_str::<T>(&text).map_err(|e| format!("{} (path={}, body[:200]={})", e, path, &text.chars().take(200).collect::<String>()))
}

pub async fn load_all() -> Result<Data, String> {
    // N4 legacy data
    let grammar: Vec<Grammar> = fetch_json("/data/grammar.json").await?;
    let vocab: Vec<Vocab> = fetch_json("/data/vocab.json").await?;
    let questions: Vec<Question> = fetch_json("/data/questions.json").await?;
    let basics: Vec<BasicTable> = fetch_json("/data/basics.json").await?;
    let comparisons: Vec<Comparison> = fetch_json("/data/comparisons.json").await?;
    let furi: HashMap<String, String> = fetch_json("/data/furi.json").await?;

    // N5-N2 additions — be permissive: if a file is empty/missing, fall back to empty vec.
    let vocab_n4: Vec<Vocab> = fetch_json("/data/vocab_n4.json").await.unwrap_or_default();
    let vocab_n2: Vec<Vocab> = fetch_json("/data/vocab_n2.json").await.unwrap_or_default();
    let vocab_n1: Vec<Vocab> = fetch_json("/data/vocab_n1.json").await.unwrap_or_default();
    let kanji_n1: Vec<Kanji> = fetch_json("/data/kanji_n1.json").await.unwrap_or_default();
    let grammar_n2n3: Vec<GrammarExt> = fetch_json("/data/grammar_n2n3.json").await.unwrap_or_default();
    let grammar_n3: Vec<GrammarExt> = fetch_json("/data/grammar_n3.json").await.unwrap_or_default();
    let grammar_n4_extra: Vec<GrammarExt> = fetch_json("/data/grammar_n4_extra.json").await.unwrap_or_default();
    let mock_questions_n1: Vec<MockQuestion> = fetch_json("/data/grammar_n1_quiz.json").await.unwrap_or_default();

    Ok(Data {
        grammar, vocab, questions, basics, comparisons, furi,
        vocab_n4, vocab_n2, vocab_n1, kanji_n1,
        grammar_n2n3, grammar_n3, grammar_n4_extra, mock_questions_n1,
    })
}
