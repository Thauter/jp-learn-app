// src/speech.rs — Web Speech API TTS (日文)
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = speechSynthesis)]
    pub static SPEECH: SpeechSynth;

    pub type SpeechSynth;
    #[wasm_bindgen(method, js_name = cancel)]
    pub fn cancel(this: &SpeechSynth);
    #[wasm_bindgen(method, js_name = speak)]
    pub fn speak(this: &SpeechSynth, utter: &SpeechUtterance);

    #[wasm_bindgen(js_class = SpeechSynthesisUtterance)]
    pub type SpeechUtterance;
    #[wasm_bindgen(constructor, js_class = SpeechSynthesisUtterance)]
    pub fn new(text: &str) -> SpeechUtterance;
    #[wasm_bindgen(method, setter, js_name = lang, js_class = SpeechSynthesisUtterance)]
    pub fn setLang(this: &SpeechUtterance, lang: &str);
    #[wasm_bindgen(method, setter, js_name = rate, js_class = SpeechSynthesisUtterance)]
    pub fn setRate(this: &SpeechUtterance, rate: f32);
    #[wasm_bindgen(method, setter, js_name = pitch, js_class = SpeechSynthesisUtterance)]
    pub fn setPitch(this: &SpeechUtterance, pitch: f32);
}

pub fn speak_jp(text: &str) {
    let u = SpeechUtterance::new(text);
    u.setLang("ja-JP");
    u.setRate(0.85);
    u.setPitch(1.0);
    SPEECH.cancel();
    SPEECH.speak(&u);
}
