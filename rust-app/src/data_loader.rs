// src/data_loader.rs — async fetch JSON
use crate::types::{BasicTable, Comparison, Grammar, Question, Vocab};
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
}

async fn fetch_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let r = Request::get(path).send().await.map_err(|e| e.to_string())?;
    let text = r.text().await.map_err(|e| e.to_string())?;
    web_sys::console::log_1(&format!("FETCH {} -> {} bytes", path, text.len()).into());
    serde_json::from_str::<T>(&text).map_err(|e| e.to_string())
}

pub async fn load_all() -> Result<Data, String> {
    let grammar: Vec<Grammar> = fetch_json("/data/grammar.json").await?;
    let vocab: Vec<Vocab> = fetch_json("/data/vocab.json").await?;
    let questions: Vec<Question> = fetch_json("/data/questions.json").await?;
    let basics: Vec<BasicTable> = fetch_json("/data/basics.json").await?;
    let comparisons: Vec<Comparison> = fetch_json("/data/comparisons.json").await?;
    let furi: HashMap<String, String> = fetch_json("/data/furi.json").await?;
    Ok(Data { grammar, vocab, questions, basics, comparisons, furi })
}
