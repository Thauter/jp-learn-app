// src/app.rs — imperative DOM builder (simple, no Leptos view! macro to avoid borrow issues)
// 用 web-sys + 直接 DOM 操作
use crate::data_loader::Data;
use crate::speech::speak_jp;
use crate::srs::{self, Rating, SrsState};
use crate::storage;
use crate::types::{Grammar, GrammarExt, Kanji, Progress, Vocab};
use gloo_storage::Storage;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, Event, HtmlElement, HtmlInputElement, Window};

const SECTIONS: &[(&str, &str)] = &[
    ("home", "首頁 Dashboard"),
    ("basics", "基礎變化表"),
    ("grammar", "N4 文法卡"),
    ("compare", "混淆比較"),
    ("flashcards", "Flashcards"),
    ("quiz", "練習題"),
    ("vocab", "單字小表"),
    ("plan", "30日溫習計劃"),
    ("srs", "SRS 溫習"),
    ("mock", "JLPT Mock"),
    ("kanji", "漢字字典"),
];

thread_local! {
    static DATA: RefCell<Option<Data>> = RefCell::new(None);
    static PROGRESS: RefCell<Progress> = RefCell::new(Progress {
        done: Vec::new(),
        fav: Vec::new(),
        vocab_status: HashMap::new(),
        last_vocab_q: None,
        quiz_score: (0, 0),
        theme: String::new(),
        fontsize: String::new(),
        show_furigana: true,
        srs_algo: "fsrs".to_string(),
        srs_state: HashMap::new(),
        target_level: "N2".to_string(),
        exam_date: String::new(),
        streak: 0,
        last_review_day: 0,
    });
    static SECTION: RefCell<&'static str> = RefCell::new("home");
    static SEARCH: RefCell<String> = RefCell::new(String::new());
    static FLASH_IDX: RefCell<usize> = RefCell::new(0);
    static FLASH_FLIPPED: RefCell<bool> = RefCell::new(false);
    static QUIZ_IDX: RefCell<usize> = RefCell::new(0);
    static QUIZ_PICKED: RefCell<Option<usize>> = RefCell::new(None);
    static QUIZ_ORDER: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    static QUIZ_REVEALED: RefCell<bool> = RefCell::new(false);
    static VIEWER_VOCAB: RefCell<Option<Vocab>> = RefCell::new(None);
    static ACTIVE_CAT: RefCell<String> = RefCell::new("全部".to_string());
    static STATUS_FILTER: RefCell<String> = RefCell::new("全部".to_string());
    static DAILY: RefCell<Vec<Vocab>> = RefCell::new(Vec::new());
    static VOCAB_QUIZ_IDX: RefCell<usize> = RefCell::new(0);
    static VOCAB_QUIZ_TARGET: RefCell<Option<(String, Vec<String>, String)>> = RefCell::new(None);
    static VOCAB_QUIZ_PICKED: RefCell<Option<usize>> = RefCell::new(None);

    // === New state for SRS / Mock / Kanji ===
    /// Current SRS session: list of card keys (e.g. "vocab_n2:焦") and the current index.
    static SRS_SESSION: RefCell<(Vec<String>, usize)> = RefCell::new((Vec::new(), 0));
    /// Current SRS card (during review): the (category, key, kanji, meaning) shown.
    static SRS_CURRENT: RefCell<Option<(String, String, String, String)>> = RefCell::new(None);
    /// Mock exam state: (order, current idx, picked, revealed, score_correct, score_total, time_left_sec).
    static MOCK_STATE: RefCell<MockState> = RefCell::new(MockState {
        order: Vec::new(),
        idx: 0,
        picked: None,
        revealed: false,
        correct: 0,
        total: 0,
        time_left: 60 * 60,
        running: false,
    });
    /// Search filter for kanji dictionary.
    static KANJI_SEARCH: RefCell<String> = RefCell::new(String::new());
}

#[derive(Clone, Debug)]
struct MockState {
    order: Vec<usize>,
    idx: usize,
    picked: Option<usize>,
    revealed: bool,
    correct: usize,
    total: usize,
    time_left: i32, // seconds
    running: bool,
}

fn window() -> Window {
    web_sys::window().expect("no window")
}
fn document() -> Document {
    window().document().expect("no document")
}
fn el(tag: &str) -> Element {
    document().create_element(tag).unwrap()
}
fn el_class(tag: &str, class: &str) -> Element {
    let e = el(tag);
    e.set_class_name(class);
    e
}
fn text_node(t: &str) -> web_sys::Node {
    document().create_text_node(t).into()
}
fn set_html(el: &Element, html: &str) {
    el.set_inner_html(html);
}
fn add_listener<F: FnMut(Event) + 'static>(target: &Element, event: &str, f: F) {
    let cb = Closure::wrap(Box::new(f) as Box<dyn FnMut(Event)>);
    target.add_event_listener_with_callback(event, cb.as_ref().unchecked_ref()).unwrap();
    cb.forget();
}

fn save_progress() {
    let p = PROGRESS.with(|p| p.borrow().clone());
    let _ = gloo_storage::LocalStorage::set("jlpt_n4_rust_progress_v1", p);
    apply_html_attrs();
}
fn apply_html_attrs() {
    let p = PROGRESS.with(|p| p.borrow().clone());
    if let Some(html) = document().document_element() {
        html.set_attribute("data-theme", &p.theme).ok();
        html.set_attribute("data-fontsize", &p.fontsize).ok();
        if p.show_furigana {
            html.set_attribute("class", "").ok();
        } else {
            html.set_attribute("class", "hide-furigana").ok();
        }
    }
}

fn set_section(s: &'static str) {
    SECTION.with(|sec| *sec.borrow_mut() = s);
    render_main();
}
fn get_section() -> &'static str { SECTION.with(|s| *s.borrow()) }

fn render_full() {
    render_sidebar();
    render_main();
    render_viewer_layer();
}

fn render_sidebar() {
    let side = match document().get_element_by_id("side") {
        Some(e) => e,
        None => return,
    };
    side.set_inner_html("");
    let brand = el_class("div", "brand");
    let logo = el_class("div", "logo");
    logo.set_text_content(Some("N4"));
    brand.append_child(&logo).ok();
    let brand_text = el_class("div", "");
    let b1 = el("b"); b1.set_text_content(Some("JLPT N4 互動大全"));
    let b2 = el_class("div", "muted"); b2.set_text_content(Some("Rust + Leptos WASM"));
    brand_text.append_child(&b1).ok();
    brand_text.append_child(&b2).ok();
    brand.append_child(&brand_text).ok();
    side.append_child(&brand).ok();
    let nav = el_class("div", "nav");
    let sec_label = el_class("div", "nav-section"); sec_label.set_text_content(Some("Study"));
    nav.append_child(&sec_label).ok();
    let cur = get_section();
    for &(id, label) in SECTIONS {
        let a = el("a");
        a.set_class_name(if cur == id { "nav-link on" } else { "nav-link" });
        a.set_text_content(Some(label));
        let id_owned = id;
        add_listener(&a, "click", move |_| set_section(id_owned));
        nav.append_child(&a).ok();
    }
    side.append_child(&nav).ok();
}

fn render_topbar(parent: &Element) {
    let bar = el_class("div", "topbar");
    let menu = el_class("button", "mobile-menu");
    menu.set_text_content(Some("☰ Menu"));
    add_listener(&menu, "click", |_| {
        if let Some(s) = document().get_element_by_id("side") {
            s.class_list().toggle("open").ok();
        }
    });
    bar.append_child(&menu).ok();

    let s = get_section();
    if s == "grammar" || s == "vocab" {
        let search = el("input");
        {
            let inp: HtmlInputElement = search.clone().unchecked_into();
            inp.set_class_name("search");
            inp.set_placeholder("Search 文法 / 例句 / 意思…");
            let cur = SEARCH.with(|s| s.borrow().clone());
            inp.set_value(&cur);
            let cb = Closure::wrap(Box::new(move |e: Event| {
                let v = e.target().unwrap().unchecked_into::<HtmlInputElement>().value();
                SEARCH.with(|s| *s.borrow_mut() = v);
                render_main();
            }) as Box<dyn FnMut(Event)>);
            search.add_event_listener_with_callback("input", cb.as_ref().unchecked_ref()).unwrap();
            cb.forget();
        }
        bar.append_child(&search).ok();
    }

    let fs_group = el_class("div", "fs-group");
    for (sz, label) in [("sm","小"),("md","中"),("lg","大"),("xl","巨"),("2xl","超大")] {
        let btn = el("button");
        let cur_sz = PROGRESS.with(|p| p.borrow().fontsize.clone());
        if cur_sz == sz { btn.set_class_name("on"); }
        btn.set_text_content(Some(label));
        let sz_owned = sz.to_string();
        let cb = Closure::wrap(Box::new(move |_| {
            PROGRESS.with(|p| p.borrow_mut().fontsize = sz_owned.clone());
            save_progress();
            render_topbar_keep(parent_placeholder());
        }) as Box<dyn FnMut(Event)>);
        btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref()).unwrap();
        cb.forget();
        fs_group.append_child(&btn).ok();
    }
    bar.append_child(&fs_group).ok();

    let furi_btn = el("button");
    let show_furi = PROGRESS.with(|p| p.borrow().show_furigana);
    furi_btn.set_text_content(Some(if show_furi { "隱藏50音" } else { "顯示50音" }));
    let cb = Closure::wrap(Box::new(move |_| {
        PROGRESS.with(|p| {
            let cur = p.borrow().show_furigana;
            p.borrow_mut().show_furigana = !cur;
        });
        save_progress();
        render_main();
    }) as Box<dyn FnMut(Event)>);
    furi_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref()).unwrap();
    cb.forget();
    bar.append_child(&furi_btn).ok();

    let theme_btn = el("button");
    let theme = PROGRESS.with(|p| p.borrow().theme.clone());
    theme_btn.set_text_content(Some(if theme == "dark" { "☀" } else { "🌙" }));
    let cb = Closure::wrap(Box::new(move |_| {
        let cur = PROGRESS.with(|p| p.borrow().theme.clone());
        let new = if cur == "dark" { "light".to_string() } else { "dark".to_string() };
        PROGRESS.with(|p| p.borrow_mut().theme = new);
        save_progress();
        render_main();
    }) as Box<dyn FnMut(Event)>);
    theme_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref()).unwrap();
    cb.forget();
    bar.append_child(&theme_btn).ok();

    parent.append_child(&bar).ok();
}

// Re-render whole topbar (helper for fontsize change)
fn parent_placeholder() -> &'static Element { static DUMMY: std::sync::OnceLock<Element> = std::sync::OnceLock::new(); DUMMY.get_or_init(|| el("div")) }
fn render_topbar_keep(_: &Element) { render_main(); }

fn render_main() {
    let main = match document().get_element_by_id("main-content") {
        Some(e) => e,
        None => return,
    };
    main.set_inner_html("");
    render_topbar(&main);
    let section = el_class("section", "");
    section.set_id(get_section());
    match get_section() {
        "home" => render_home(&section),
        "basics" => render_basics(&section),
        "grammar" => render_grammar(&section),
        "compare" => render_compare(&section),
        "flashcards" => render_flashcards(&section),
        "quiz" => render_quiz(&section),
        "vocab" => render_vocab(&section),
        "plan" => render_plan(&section),
        "srs" => render_srs(&section),
        "mock" => render_mock(&section),
        "kanji" => render_kanji(&section),
        _ => {}
    }
    main.append_child(&section).ok();
    render_sidebar();
    render_viewer_layer();
}

fn make_btn(label: &str, class: &str) -> Element {
    let b = el("button");
    if !class.is_empty() { b.set_class_name(class); }
    b.set_text_content(Some(label));
    b
}

fn render_home(parent: &Element) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let hero = el_class("section", "hero");
    hero.set_id("home");
    let grid = el_class("div", "hero-grid");
    let left = el_class("div", "");
    let p1 = el_class("p", "muted"); p1.set_text_content(Some("由零開始讀到考試 · Rust + Leptos 純前端 WASM"));
    left.append_child(&p1).ok();
    let h1 = el("h1"); h1.set_text_content(Some("JLPT N4 文法大全 互動溫書網頁"));
    left.append_child(&h1).ok();
    let desc = el("p");
    desc.set_text_content(Some("呢版係可以真係用嚟溫：文法卡可搜尋、可收藏、可標記完成；Flashcard 可以抽問；Quiz 有 ABCD 洗牌、即時答案同錯題提示。🔊 撳漢字或文法即用 TTS 讀出嚟。"));
    left.append_child(&desc).ok();
    let actions = el_class("div", "actions");
    let g_gram = make_btn("開始溫文法", "btn primary");
    add_listener(&g_gram, "click", |_| set_section("grammar"));
    actions.append_child(&g_gram).ok();
    let g_quiz = make_btn("做練習題", "btn");
    add_listener(&g_quiz, "click", |_| set_section("quiz"));
    actions.append_child(&g_quiz).ok();
    let g_vocab = make_btn("背單字", "btn");
    add_listener(&g_vocab, "click", |_| set_section("vocab"));
    actions.append_child(&g_vocab).ok();
    let exp = make_btn("匯出進度", "");
    let exp_cb = Closure::wrap(Box::new(move |_| {
        let p = PROGRESS.with(|p| p.borrow().clone());
        if let Ok(s) = serde_json::to_string_pretty(&p) {
            if let Some(w) = web_sys::window() {
                let _ = w.navigator().clipboard().write_text(&s);
            }
            web_sys::window().and_then(|w| Some(w.alert_with_message("進度已複製到 clipboard")));
        }
    }) as Box<dyn FnMut(Event)>);
    exp.add_event_listener_with_callback("click", exp_cb.as_ref().unchecked_ref()).unwrap();
    exp_cb.forget();
    actions.append_child(&exp).ok();
    let reset = make_btn("清除進度", "");
    let rst_cb = Closure::wrap(Box::new(move |_| {
        if let Some(w) = web_sys::window() {
            if w.confirm_with_message("清除所有進度？").unwrap_or(false) {
                PROGRESS.with(|p| *p.borrow_mut() = Progress {
                    done: Vec::new(),
                    fav: Vec::new(),
                    vocab_status: HashMap::new(),
                    last_vocab_q: None,
                    quiz_score: (0, 0),
                    theme: "light".to_string(),
                    fontsize: "md".to_string(),
                    show_furigana: true,
                    srs_algo: "fsrs".to_string(),
                    srs_state: HashMap::new(),
                    target_level: "N2".to_string(),
                    exam_date: String::new(),
                    streak: 0,
                    last_review_day: 0,
                });
                save_progress();
                render_main();
            }
        }
    }) as Box<dyn FnMut(Event)>);
    reset.add_event_listener_with_callback("click", rst_cb.as_ref().unchecked_ref()).unwrap();
    rst_cb.forget();
    actions.append_child(&reset).ok();
    left.append_child(&actions).ok();
    grid.append_child(&left).ok();

    let right = el_class("div", "card");
    let h3 = el("h3"); h3.set_text_content(Some("今日打法"));
    right.append_child(&h3).ok();
    for txt in ["1. 先睇 基礎變化表","2. 每日清 10 張文法卡 + 12 個單字","3. 做 20 題 Quiz","4. 錯題即刻收藏，考前返炒"] {
        let p = el("p"); p.set_text_content(Some(txt));
        right.append_child(&p).ok();
    }
    grid.append_child(&right).ok();
    hero.append_child(&grid).ok();

    let stats = el_class("div", "stats");
    let total = data.grammar.len();
    let done = PROGRESS.with(|p| p.borrow().done.len());
    let fav = PROGRESS.with(|p| p.borrow().fav.len());
    let (c, t) = PROGRESS.with(|p| p.borrow().quiz_score);
    let score_txt = if t == 0 { "—".to_string() } else { format!("{}%", c * 100 / t) };
    // SRS counts
    let today = srs::today();
    let state_map = PROGRESS.with(|p| p.borrow().srs_state.clone());
    let total_srs: usize = srs_pool().len();
    let mut due_now = 0usize;
    let mut mature = 0usize;
    let mut sum_ret = 0.0f32; let mut n = 0;
    for (cat, key, _, _) in srs_pool() {
        let id = format!("{}:{}", cat, key);
        if let Some(s) = state_map.get(&id) {
            if srs::is_due(s, today) { due_now += 1; }
            if s.reps >= 5 && s.interval >= 21.0 { mature += 1; }
            sum_ret += srs::retention(s, today); n += 1;
        }
    }
    let avg_ret = if n > 0 { (sum_ret / n as f32) * 100.0 } else { 0.0 };
    let streak = PROGRESS.with(|p| p.borrow().streak);
    for (val, label) in [
        (total.to_string(),"N4 文法"),
        (format!("{} / {}", done, total),"完成度"),
        (fav.to_string(),"收藏"),
        (score_txt,"Quiz 正確率"),
        (total_srs.to_string(),"SRS 卡"),
        (due_now.to_string(),"今日到期"),
        (mature.to_string(),"已熟卡"),
        (format!("{:.0}%", avg_ret),"平均留記"),
        (streak.to_string(),"連續日"),
    ] {
        let s = el_class("div", "stat");
        let b = el("b"); b.set_text_content(Some(&val));
        let sp = el("span"); sp.set_text_content(Some(label));
        s.append_child(&b).ok(); s.append_child(&sp).ok();
        stats.append_child(&s).ok();
    }
    hero.append_child(&stats).ok();

    // SRS entry buttons
    let srs_actions = el_class("div", "actions");
    let srs_btn = make_btn("🧠 開始 SRS 溫習", "btn primary");
    add_listener(&srs_btn, "click", |_| set_section("srs"));
    srs_actions.append_child(&srs_btn).ok();
    let mock_btn = make_btn("📝 JLPT Mock 模擬試", "btn");
    add_listener(&mock_btn, "click", |_| set_section("mock"));
    srs_actions.append_child(&mock_btn).ok();
    let kanji_btn = make_btn("🔍 漢字字典", "btn");
    add_listener(&kanji_btn, "click", |_| set_section("kanji"));
    srs_actions.append_child(&kanji_btn).ok();
    let exp_btn = make_btn("📥 匯出 Anki", "btn");
    add_listener(&exp_btn, "click", |_| export_anki_txt());
    srs_actions.append_child(&exp_btn).ok();
    hero.append_child(&srs_actions).ok();
    parent.append_child(&hero).ok();
}

fn render_basics(parent: &Element) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let h2 = el("h2"); h2.set_text_content(Some("Part 1｜基礎變化表"));
    parent.append_child(&h2).ok();
    let note = el_class("div", "section-note");
    note.set_text_content(Some("N4 唔係背句型名就得，最麻煩係接續。て形、ない形、た形唔熟，後面會一路甩轆。"));
    parent.append_child(&note).ok();
    for t in &data.basics {
        let card = el_class("div", "card");
        card.set_attribute("style","margin-bottom:14px").ok();
        let h3 = el("h3"); h3.set_text_content(Some(&t.title));
        card.append_child(&h3).ok();
        let wrap = el_class("div", "table-wrap");
        let table = el("table");
        let tbody = el("tbody");
        for row in &t.rows {
            let tr = el("tr");
            for c in row {
                let td = el_class("td", "jp");
                let s = c.clone();
                let html = data.furi.get(&s).cloned().unwrap_or(c.clone());
                td.set_inner_html(&html);
                tr.append_child(&td).ok();
            }
            tbody.append_child(&tr).ok();
        }
        table.append_child(&tbody).ok();
        wrap.append_child(&table).ok();
        card.append_child(&wrap).ok();
        parent.append_child(&card).ok();
    }
}

fn render_html(s: &str, furi: &HashMap<String, String>) -> String {
    furi.get(s).cloned().unwrap_or_else(|| s.to_string())
}
fn strip_ruby(s: &str) -> String {
    s.replace("<ruby>", "").replace("</ruby>", "").replace("<rt>", "").replace("</rt>", "")
}

fn render_grammar(parent: &Element) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let h2 = el("h2"); h2.set_text_content(Some("Part 2｜N4 文法卡"));
    parent.append_child(&h2).ok();

    // cats
    let mut cats: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for g in &data.grammar { if !seen.contains(&g.cat) { seen.insert(g.cat.clone()); cats.push(g.cat.clone()); } }
    cats.sort();
    let filters = el_class("div", "filters");
    let all_btn = make_btn("全部", "chip");
    if ACTIVE_CAT.with(|c| c.borrow().clone()) == "全部" { all_btn.set_class_name("chip active"); }
    add_listener(&all_btn, "click", |_| {
        ACTIVE_CAT.with(|c| *c.borrow_mut() = "全部".to_string());
        render_main();
    });
    filters.append_child(&all_btn).ok();
    for cat in &cats {
        let b = make_btn(cat, "chip");
        let cat_active = ACTIVE_CAT.with(|c| c.borrow().clone());
        if cat_active == *cat { b.set_class_name("chip active"); }
        let cat_owned = cat.clone();
        add_listener(&b, "click", move |_| {
            ACTIVE_CAT.with(|c| *c.borrow_mut() = cat_owned.clone());
            render_main();
        });
        filters.append_child(&b).ok();
    }
    parent.append_child(&filters).ok();

    let q = SEARCH.with(|s| s.borrow().to_lowercase());
    let active_cat = ACTIVE_CAT.with(|c| c.borrow().clone());
    let grid = el_class("div", "grid");
    for g in &data.grammar {
        if active_cat != "全部" && g.cat != active_cat { continue; }
        if !q.is_empty() {
            let m = g.title.to_lowercase().contains(&q)
                || g.meaning.to_lowercase().contains(&q)
                || g.example.to_lowercase().contains(&q)
                || g.translation.to_lowercase().contains(&q)
                || g.kana.to_lowercase().contains(&q);
            if !m { continue; }
        }
        let card = el_class("div", "card");
        let title_row = el_class("div", "grammar-title");
        let h3 = el_class("h3", "jp");
        h3.set_inner_html(&render_html(&g.title, &data.furi));
        title_row.append_child(&h3).ok();
        let tag = el_class("span", "tag");
        tag.set_text_content(Some(&g.cat));
        title_row.append_child(&tag).ok();
        card.append_child(&title_row).ok();

        let meaning_p = el("p");
        let mb = el("b"); mb.set_text_content(Some(&g.meaning));
        meaning_p.append_child(&mb).ok();
        card.append_child(&meaning_p).ok();

        let formula = el_class("div", "formula jp");
        formula.set_inner_html(&render_html(&g.connect, &data.furi));
        card.append_child(&formula).ok();

        let example = el_class("div", "example");
        let ex_inner = el_class("div", "jp");
        ex_inner.set_inner_html(&render_html(&g.example, &data.furi));
        example.append_child(&ex_inner).ok();
        let tr = el_class("p", "muted");
        tr.set_text_content(Some(&g.translation));
        example.append_child(&tr).ok();
        card.append_child(&example).ok();

        let trap_p = el_class("p", "trap");
        trap_p.set_text_content(Some(&format!("⚠ {}", g.trap)));
        card.append_child(&trap_p).ok();

        let actions = el_class("div", "actions");
        let id_done = g.id;
        let is_done = PROGRESS.with(|p| p.borrow().done.contains(&id_done));
        let done_btn = make_btn(if is_done { "✓ 已完成" } else { "標記完成" }, "done");
        if is_done { done_btn.set_class_name("done on"); }
        add_listener(&done_btn, "click", move |_| {
            PROGRESS.with(|p| {
                let mut pp = p.borrow_mut();
                if pp.done.contains(&id_done) { pp.done.retain(|x| *x != id_done); }
                else { pp.done.push(id_done); }
            });
            save_progress();
            render_main();
        });
        actions.append_child(&done_btn).ok();

        let id_fav = g.id;
        let is_fav = PROGRESS.with(|p| p.borrow().fav.contains(&id_fav));
        let fav_btn = make_btn(if is_fav { "★ 已收藏" } else { "☆ 收藏" }, "star");
        if is_fav { fav_btn.set_class_name("star on"); }
        add_listener(&fav_btn, "click", move |_| {
            PROGRESS.with(|p| {
                let mut pp = p.borrow_mut();
                if pp.fav.contains(&id_fav) { pp.fav.retain(|x| *x != id_fav); }
                else { pp.fav.push(id_fav); }
            });
            save_progress();
            render_main();
        });
        actions.append_child(&fav_btn).ok();

        let kana_plain = strip_ruby(&g.kana);
        let speak_btn = make_btn("🔊 讀", "");
        add_listener(&speak_btn, "click", move |_| speak_jp(&kana_plain));
        actions.append_child(&speak_btn).ok();

        card.append_child(&actions).ok();
        grid.append_child(&card).ok();
    }
    parent.append_child(&grid).ok();
}

fn render_compare(parent: &Element) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let h2 = el("h2"); h2.set_text_content(Some("Part 3｜常見混淆比較"));
    parent.append_child(&h2).ok();
    let grid = el_class("div", "grid");
    for c in &data.comparisons {
        let card = el_class("div", "card");
        let h3 = el("h3");
        let sa = el_class("span", "jp");
        sa.set_inner_html(&render_html(c.a(), &data.furi));
        h3.append_child(&sa).ok();
        let speak_a_plain = strip_ruby(c.a());
        let sb = make_btn("🔊", "");
        sb.set_attribute("style", "font-size:0.7em; padding:4px 8px; margin-left:4px").ok();
        add_listener(&sb, "click", move |_| speak_jp(&speak_a_plain));
        h3.append_child(&sb).ok();
        let vs = el("span"); vs.set_text_content(Some(" vs "));
        h3.append_child(&vs).ok();
        let sbb = el_class("span", "jp");
        sbb.set_inner_html(&render_html(c.b(), &data.furi));
        h3.append_child(&sbb).ok();
        let speak_b_plain = strip_ruby(c.b());
        let sbb2 = make_btn("🔊", "");
        sbb2.set_attribute("style", "font-size:0.7em; padding:4px 8px; margin-left:4px").ok();
        add_listener(&sbb2, "click", move |_| speak_jp(&speak_b_plain));
        h3.append_child(&sbb2).ok();
        card.append_child(&h3).ok();
        let diff = el("p"); diff.set_text_content(Some(c.diff()));
        card.append_child(&diff).ok();
        grid.append_child(&card).ok();
    }
    parent.append_child(&grid).ok();
}

fn render_flashcards(parent: &Element) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let h2 = el("h2"); h2.set_text_content(Some("Part 4｜Flashcards"));
    parent.append_child(&h2).ok();
    let total = data.grammar.len();
    let idx = FLASH_IDX.with(|i| *i.borrow());
    if idx >= total { FLASH_IDX.with(|i| *i.borrow_mut() = 0); }
    let g = &data.grammar[FLASH_IDX.with(|i| *i.borrow())];

    let card = el_class("div", "card flash");
    let inner = el("div");
    let hint = el_class("p", "muted");
    hint.set_text_content(Some(&format!("㩒卡反轉 · {}/{}", FLASH_IDX.with(|i| *i.borrow()) + 1, total)));
    inner.append_child(&hint).ok();
    let front = el_class("div", "big jp");
    front.set_inner_html(&render_html(&g.title, &data.furi));
    inner.append_child(&front).ok();
    let flipped = FLASH_FLIPPED.with(|f| *f.borrow());
    if flipped {
        let back = el_class("p", "");
        let span = el_class("span", "jp");
        span.set_inner_html(&render_html(&g.example, &data.furi));
        back.append_child(&span).ok();
        inner.append_child(&back).ok();
        let trans = el_class("p", "hint");
        trans.set_text_content(Some(&g.translation));
        inner.append_child(&trans).ok();
    }
    let card_clone = card.clone();
    add_listener(&card, "click", move |_| {
        FLASH_FLIPPED.with(|f| *f.borrow_mut() = !*f.borrow());
        render_main();
    });
    card.append_child(&inner).ok();
    parent.append_child(&card).ok();

    let actions = el_class("div", "actions");
    actions.set_attribute("style", "justify-content:center").ok();
    let prev_btn = make_btn("上一張", "");
    add_listener(&prev_btn, "click", |_| {
        let total = DATA.with(|d| d.borrow().as_ref().map(|x| x.grammar.len()).unwrap_or(1));
        FLASH_IDX.with(|i| *i.borrow_mut() = if *i.borrow() == 0 { total - 1 } else { *i.borrow() - 1 });
        FLASH_FLIPPED.with(|f| *f.borrow_mut() = false);
        render_main();
    });
    actions.append_child(&prev_btn).ok();
    let rand_btn = make_btn("隨機抽", "");
    add_listener(&rand_btn, "click", |_| {
        let total = DATA.with(|d| d.borrow().as_ref().map(|x| x.grammar.len()).unwrap_or(1));
        let r = js_sys::Math::random() * total as f64;
        FLASH_IDX.with(|i| *i.borrow_mut() = r as usize);
        FLASH_FLIPPED.with(|f| *f.borrow_mut() = false);
        render_main();
    });
    actions.append_child(&rand_btn).ok();
    let next_btn = make_btn("下一張", "");
    add_listener(&next_btn, "click", |_| {
        let total = DATA.with(|d| d.borrow().as_ref().map(|x| x.grammar.len()).unwrap_or(1));
        FLASH_IDX.with(|i| *i.borrow_mut() = (*i.borrow() + 1) % total);
        FLASH_FLIPPED.with(|f| *f.borrow_mut() = false);
        render_main();
    });
    actions.append_child(&next_btn).ok();
    let kana_plain = strip_ruby(&g.kana);
    let speak_btn = make_btn("🔊 讀", "");
    add_listener(&speak_btn, "click", move |_| speak_jp(&kana_plain));
    actions.append_child(&speak_btn).ok();
    parent.append_child(&actions).ok();
    let _ = card_clone;
}

fn render_quiz(parent: &Element) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let total = data.questions.len();
    let order = QUIZ_ORDER.with(|o| o.borrow().clone());
    if order.len() != total {
        let mut v: Vec<usize> = (0..total).collect();
        for i in (1..v.len()).rev() {
            let r = js_sys::Math::random() * (i + 1) as f64;
            let j = r as usize;
            v.swap(i, j);
        }
        QUIZ_ORDER.with(|o| *o.borrow_mut() = v.clone());
    }
    let order = QUIZ_ORDER.with(|o| o.borrow().clone());
    let idx = QUIZ_IDX.with(|i| *i.borrow()) % total;
    let q = &data.questions[order[idx]];

    let h2 = el("h2"); h2.set_text_content(Some("Part 5｜N4 練習題"));
    parent.append_child(&h2).ok();
    let card = el_class("div", "card quiz");
    let meta = el_class("p", "muted");
    meta.set_text_content(Some(&format!("第 {} 題 / {} · 文法：{}", idx + 1, total, q.grammar)));
    card.append_child(&meta).ok();
    let qh = el_class("h3", "jp");
    qh.set_inner_html(&render_html(&q.q, &data.furi));
    card.append_child(&qh).ok();

    // shuffle options
    let mut opts: Vec<(usize, String)> = q.options.iter().enumerate().map(|(i, s)| (i, s.clone())).collect();
    for i in (1..opts.len()).rev() {
        let r = js_sys::Math::random() * (i + 1) as f64;
        let j = r as usize;
        opts.swap(i, j);
    }
    let revealed = QUIZ_REVEALED.with(|r| *r.borrow());
    for (di, (orig_i, opt)) in opts.iter().enumerate() {
        let btn = el_class("button", "option");
        let label = format!("{}. {}", (b'A' + di as u8) as char, opt);
        btn.set_text_content(Some(&label));
        if revealed {
            if *orig_i == q.answer {
                btn.set_class_name("option correct");
            } else if QUIZ_PICKED.with(|p| *p.borrow() == Some(di)) {
                btn.set_class_name("option wrong");
            }
            let btn_el: web_sys::HtmlButtonElement = btn.clone().unchecked_into();
            btn_el.set_disabled(true);
        }
        let orig_i_owned = *orig_i;
        let q_ans = q.answer;
        let total_owned = total;
        let opt_text = opt.clone();
        let di_owned = di;
        add_listener(&btn, "click", move |_| {
            if QUIZ_REVEALED.with(|r| *r.borrow()) { return; }
            QUIZ_PICKED.with(|p| *p.borrow_mut() = Some(di_owned));
            QUIZ_REVEALED.with(|r| *r.borrow_mut() = true);
            PROGRESS.with(|p| {
                let mut pp = p.borrow_mut();
                pp.quiz_score.1 += 1;
                if orig_i_owned == q_ans { pp.quiz_score.0 += 1; }
            });
            save_progress();
            render_main();
            let _ = total_owned;
            let _ = opt_text;
        });
        card.append_child(&btn).ok();
    }
    if revealed {
        let note = el("p");
        note.set_text_content(Some(&q.note));
        card.append_child(&note).ok();
    }
    let actions = el_class("div", "actions");
    let next_btn = make_btn("下一題", "");
    add_listener(&next_btn, "click", move |_| {
        let total = DATA.with(|d| d.borrow().as_ref().map(|x| x.questions.len()).unwrap_or(1));
        QUIZ_IDX.with(|i| *i.borrow_mut() = (*i.borrow() + 1) % total);
        QUIZ_PICKED.with(|p| *p.borrow_mut() = None);
        QUIZ_REVEALED.with(|r| *r.borrow_mut() = false);
        render_main();
    });
    actions.append_child(&next_btn).ok();
    let restart_btn = make_btn("重新開始", "");
    add_listener(&restart_btn, "click", move |_| {
        let total = DATA.with(|d| d.borrow().as_ref().map(|x| x.questions.len()).unwrap_or(1));
        QUIZ_IDX.with(|i| *i.borrow_mut() = 0);
        QUIZ_PICKED.with(|p| *p.borrow_mut() = None);
        QUIZ_REVEALED.with(|r| *r.borrow_mut() = false);
        PROGRESS.with(|p| p.borrow_mut().quiz_score = (0, 0));
        let mut v: Vec<usize> = (0..total).collect();
        for i in (1..v.len()).rev() {
            let r = js_sys::Math::random() * (i + 1) as f64;
            let j = r as usize;
            v.swap(i, j);
        }
        QUIZ_ORDER.with(|o| *o.borrow_mut() = v);
        save_progress();
        render_main();
    });
    actions.append_child(&restart_btn).ok();
    card.append_child(&actions).ok();
    let (c, t) = PROGRESS.with(|p| p.borrow().quiz_score);
    let score_txt = if t == 0 { "—".to_string() } else { format!("{} / {} ({}%)", c, t, c * 100 / t) };
    let score_p = el_class("p", "muted");
    score_p.set_text_content(Some(&format!("正確率：{}", score_txt)));
    card.append_child(&score_p).ok();
    parent.append_child(&card).ok();
}

fn pick_daily(force_refresh: bool) {
    if !force_refresh && !DAILY.with(|d| d.borrow().is_empty()) { return; }
    let data = DATA.with(|d| d.borrow().clone());
    if let Some(data) = data {
        let mut pool: Vec<Vocab> = Vec::new();
        for v in &data.vocab {
            let st = PROGRESS.with(|p| p.borrow().vocab_status.get(&v.kanji).cloned().unwrap_or_else(|| "new".to_string()));
            if st != "mastered" {
                pool.push(v.clone());
            }
        }
        for i in (1..pool.len()).rev() {
            let r = js_sys::Math::random() * (i + 1) as f64;
            let j = r as usize;
            pool.swap(i, j);
        }
        DAILY.with(|d| *d.borrow_mut() = pool.into_iter().take(12).collect());
    }
}

fn review_due() {
    let data = DATA.with(|d| d.borrow().clone());
    if let Some(data) = data {
        let mut due: Vec<Vocab> = Vec::new();
        for v in &data.vocab {
            let st = PROGRESS.with(|p| p.borrow().vocab_status.get(&v.kanji).cloned().unwrap_or_else(|| "new".to_string()));
            if st == "learning" || st == "due" || st == "new" {
                due.push(v.clone());
            }
            if due.len() >= 12 { break; }
        }
        DAILY.with(|d| *d.borrow_mut() = due);
    }
}

fn pick_vocab_quiz() {
    let data = DATA.with(|d| d.borrow().clone());
    if let Some(data) = data {
        let pool = get_filtered_vocab(&data);
        if pool.is_empty() { return; }
        let r = (js_sys::Math::random() * pool.len() as f64) as usize;
        let correct = pool[r].clone();
        let mut opts = vec![correct.meaning.clone()];
        let mut used: HashSet<String> = HashSet::new();
        used.insert(correct.meaning.clone());
        while opts.len() < 4 {
            let r2 = (js_sys::Math::random() * data.vocab.len() as f64) as usize;
            let m = data.vocab[r2].meaning.clone();
            if !used.contains(&m) {
                used.insert(m.clone());
                opts.push(m);
            }
        }
        for i in (1..opts.len()).rev() {
            let r2 = js_sys::Math::random() * (i + 1) as f64;
            let j = r2 as usize;
            opts.swap(i, j);
        }
        VOCAB_QUIZ_TARGET.with(|t| *t.borrow_mut() = Some((correct.kanji, opts, correct.meaning)));
        VOCAB_QUIZ_PICKED.with(|p| *p.borrow_mut() = None);
    }
}

fn get_filtered_vocab(data: &Data) -> Vec<Vocab> {
    let q = SEARCH.with(|s| s.borrow().to_lowercase());
    let cat = ACTIVE_CAT.with(|c| c.borrow().clone());
    let st = STATUS_FILTER.with(|s| s.borrow().clone());
    let mut out: Vec<Vocab> = Vec::new();
    for v in &data.vocab {
        let cat_ok = cat.is_empty() || cat == "全部" || v.cat == cat;
        let cur_st = PROGRESS.with(|p| p.borrow().vocab_status.get(&v.kanji).cloned().unwrap_or_else(|| "new".to_string()));
        let st_ok = st.is_empty() || st == "全部" || cur_st == st;
        let q_ok = q.is_empty()
            || v.kanji.to_lowercase().contains(&q)
            || v.kana.to_lowercase().contains(&q)
            || v.romaji.to_lowercase().contains(&q)
            || v.meaning.to_lowercase().contains(&q)
            || v.example.to_lowercase().contains(&q);
        if cat_ok && st_ok && q_ok {
            out.push(v.clone());
        }
    }
    out
}

fn render_vocab(parent: &Element) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };

    pick_daily(false);
    if VOCAB_QUIZ_TARGET.with(|t| t.borrow().is_none()) {
        pick_vocab_quiz();
    }

    let h2 = el("h2"); h2.set_text_content(Some("Part 6｜N4 單字訓練場"));
    parent.append_child(&h2).ok();
    let note = el_class("div", "section-note");
    note.set_text_content(Some("撳單字即放大 · 用 TTS 讀出嚟 · 揀狀態記住自己溫到邊。"));
    parent.append_child(&note).ok();

    // stats
    let total = data.vocab.len();
    let stats = el_class("div", "vocab-stats");
    let n_new = data.vocab.iter().filter(|v| {
        let s = PROGRESS.with(|p| p.borrow().vocab_status.get(&v.kanji).cloned().unwrap_or_else(|| "new".to_string()));
        s == "new"
    }).count();
    let n_learn = data.vocab.iter().filter(|v| {
        let s = PROGRESS.with(|p| p.borrow().vocab_status.get(&v.kanji).cloned().unwrap_or_else(|| "new".to_string()));
        s == "learning"
    }).count();
    let n_master = data.vocab.iter().filter(|v| {
        let s = PROGRESS.with(|p| p.borrow().vocab_status.get(&v.kanji).cloned().unwrap_or_else(|| "new".to_string()));
        s == "mastered"
    }).count();
    for (val, label) in [(total.to_string(),"單字總數"),(n_new.to_string(),"未開始"),(n_learn.to_string(),"學習中"),(n_master.to_string(),"已熟習")] {
        let s = el_class("div", "stat");
        let b = el("b"); b.set_text_content(Some(&val));
        let sp = el("span"); sp.set_text_content(Some(label));
        s.append_child(&b).ok(); s.append_child(&sp).ok();
        stats.append_child(&s).ok();
    }
    parent.append_child(&stats).ok();

    // daily batch
    let daily_card = el_class("div", "card vocab-card");
    let head = el_class("div", "study-head");
    let h_left = el("div");
    let h3 = el("h3"); h3.set_text_content(Some("今日溫習組"));
    h_left.append_child(&h3).ok();
    let pm = el_class("p", "muted"); pm.set_text_content(Some("撳單字放大 · 撳 🔊 讀出嚟 · 自己讀完先標記狀態。"));
    h_left.append_child(&pm).ok();
    head.append_child(&h_left).ok();
    let h_actions = el_class("div", "actions");
    let pick_btn = make_btn("換一批", "");
    add_listener(&pick_btn, "click", |_| {
        pick_daily(true);
        render_main();
    });
    h_actions.append_child(&pick_btn).ok();
    let due_btn = make_btn("只溫未熟", "");
    add_listener(&due_btn, "click", |_| {
        review_due();
        render_main();
    });
    h_actions.append_child(&due_btn).ok();
    head.append_child(&h_actions).ok();
    daily_card.append_child(&head).ok();

    let grid = el_class("div", "daily-word-grid");
    for v in DAILY.with(|d| d.borrow().clone()) {
        let card = el_class("div", "daily-word-card");
        let btn = el_class("button", "word-viewer-btn jp");
        btn.set_inner_html(&render_html(&v.kanji, &data.furi));
        let v_clone = v.clone();
        add_listener(&btn, "click", move |_| {
            VIEWER_VOCAB.with(|x| *x.borrow_mut() = Some(v_clone.clone()));
            render_viewer_layer();
        });
        card.append_child(&btn).ok();
        let reading = el_class("p", "reading");
        let kana_t = text_node(&v.kana);
        reading.append_child(&kana_t).ok();
        let sp = el("span"); sp.set_class_name("romaji");
        sp.set_text_content(Some(&format!(" {}", v.romaji)));
        reading.append_child(&sp).ok();
        card.append_child(&reading).ok();
        let mp = el_class("p", "muted"); mp.set_text_content(Some(&v.meaning));
        card.append_child(&mp).ok();
        let acts = el_class("div", "small-actions");
        let kana_for_speak = v.kana.clone();
        let sb = make_btn("🔊", "");
        add_listener(&sb, "click", move |_| speak_jp(&kana_for_speak));
        acts.append_child(&sb).ok();
        for (label, st) in [("未開始","new"),("學習中","learning"),("已熟","mastered")] {
            let v_owned = v.clone();
            let b = make_btn(label, "");
            add_listener(&b, "click", move |_| {
                PROGRESS.with(|p| { p.borrow_mut().vocab_status.insert(v_owned.kanji.clone(), st.to_string()); });
                save_progress();
                render_main();
            });
            acts.append_child(&b).ok();
        }
        card.append_child(&acts).ok();
        grid.append_child(&card).ok();
    }
    daily_card.append_child(&grid).ok();
    parent.append_child(&daily_card).ok();

    // vocab quiz
    let qcard = el_class("div", "card vocab-quiz");
    let qhead = el_class("div", "study-head");
    let qh3 = el("h3"); qh3.set_text_content(Some("單字 Quick Quiz"));
    qhead.append_child(&qh3).ok();
    let qnext = make_btn("換題", "");
    add_listener(&qnext, "click", |_| {
        pick_vocab_quiz();
        render_main();
    });
    qhead.append_child(&qnext).ok();
    qcard.append_child(&qhead).ok();
    let target = VOCAB_QUIZ_TARGET.with(|t| t.borrow().clone());
    if let Some((kanji, opts, correct_meaning)) = target {
        let qp = el_class("p", "vocab-quiz-question jp");
        qp.set_inner_html(&render_html(&kanji, &data.furi));
        qcard.append_child(&qp).ok();
        for (i, opt) in opts.iter().enumerate() {
            let b = el_class("button", "option");
            b.set_text_content(Some(opt));
            let picked = VOCAB_QUIZ_PICKED.with(|p| *p.borrow());
            if let Some(pi) = picked {
                if opt == &correct_meaning {
                    b.set_class_name("option correct");
                } else if pi == i {
                    b.set_class_name("option wrong");
                }
                let bel: web_sys::HtmlButtonElement = b.clone().unchecked_into();
                bel.set_disabled(true);
            }
            let i_owned = i;
            add_listener(&b, "click", move |_| {
                VOCAB_QUIZ_PICKED.with(|p| *p.borrow_mut() = Some(i_owned));
                render_main();
            });
            qcard.append_child(&b).ok();
        }
        if VOCAB_QUIZ_PICKED.with(|p| p.borrow().is_some()) {
            let ans = el_class("p", "muted");
            ans.set_text_content(Some(&format!("答案：{}", correct_meaning)));
            qcard.append_child(&ans).ok();
        }
    }
    parent.append_child(&qcard).ok();

    // full vocab
    let h3 = el("h3"); h3.set_attribute("style", "margin-top:28px").ok();
    h3.set_text_content(Some("完整單字庫"));
    parent.append_child(&h3).ok();
    let tools = el_class("div", "vocab-tools");
    let search = el("input");
    {
        let inp: HtmlInputElement = search.clone().unchecked_into();
        inp.set_class_name("search");
        inp.set_placeholder("搜尋：予約 / よやく / yoyaku / 預約");
        let cur = SEARCH.with(|s| s.borrow().clone());
        inp.set_value(&cur);
        let cb = Closure::wrap(Box::new(move |e: Event| {
            let v = e.target().unwrap().unchecked_into::<HtmlInputElement>().value();
            SEARCH.with(|s| *s.borrow_mut() = v);
            render_main();
        }) as Box<dyn FnMut(Event)>);
        search.add_event_listener_with_callback("input", cb.as_ref().unchecked_ref()).unwrap();
        cb.forget();
    }
    tools.append_child(&search).ok();

    // cat select
    let mut cats: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for v in &data.vocab { if !seen.contains(&v.cat) { seen.insert(v.cat.clone()); cats.push(v.cat.clone()); } }
    cats.sort();
    let sel_cat = el("select");
    {
        let sel_cat_el: web_sys::HtmlSelectElement = sel_cat.clone().unchecked_into();
        sel_cat_el.set_class_name("search");
        let active_cat = ACTIVE_CAT.with(|c| c.borrow().clone());
        for c in std::iter::once("全部".to_string()).chain(cats.iter().cloned()) {
            let opt = el("option"); opt.set_text_content(Some(&c));
            if c == active_cat || (active_cat.is_empty() && c == "全部") {
                let optel: web_sys::HtmlOptionElement = opt.clone().unchecked_into();
                optel.set_selected(true);
            }
            sel_cat.append_child(&opt).ok();
        }
        let cb2 = Closure::wrap(Box::new(move |e: Event| {
            let v = e.target().unwrap().unchecked_into::<web_sys::HtmlSelectElement>().value();
            ACTIVE_CAT.with(|c| *c.borrow_mut() = v);
            render_main();
        }) as Box<dyn FnMut(Event)>);
        sel_cat.add_event_listener_with_callback("change", cb2.as_ref().unchecked_ref()).unwrap();
        cb2.forget();
    }
    tools.append_child(&sel_cat).ok();

    // status select
    let sel_st = el("select");
    {
        let sel_st_el: web_sys::HtmlSelectElement = sel_st.clone().unchecked_into();
        sel_st_el.set_class_name("search");
        let st_active = STATUS_FILTER.with(|s| s.borrow().clone());
        for (val, label) in [("全部","全部狀態"),("new","未開始"),("learning","學習中"),("mastered","已熟習")] {
            let opt = el("option"); opt.set_text_content(Some(label));
            opt.set_attribute("value", val).ok();
            if (st_active.is_empty() && val == "全部") || st_active == val {
                let optel: web_sys::HtmlOptionElement = opt.clone().unchecked_into();
                optel.set_selected(true);
            }
            sel_st.append_child(&opt).ok();
        }
        let cb3 = Closure::wrap(Box::new(move |e: Event| {
            let v = e.target().unwrap().unchecked_into::<web_sys::HtmlSelectElement>().value();
            STATUS_FILTER.with(|s| *s.borrow_mut() = v);
            render_main();
        }) as Box<dyn FnMut(Event)>);
        sel_st.add_event_listener_with_callback("change", cb3.as_ref().unchecked_ref()).unwrap();
        cb3.forget();
    }
    tools.append_child(&sel_st).ok();
    parent.append_child(&tools).ok();

    let filtered = get_filtered_vocab(&data);
    let count_p = el_class("p", "muted");
    count_p.set_text_content(Some(&format!("顯示 {} / {} 個", filtered.len(), total)));
    parent.append_child(&count_p).ok();
    let grid = el_class("div", "grid");
    for v in &filtered {
        let card = el_class("div", "card vocab-card");
        let title_row = el_class("div", "grammar-title");
        let btn = el_class("button", "word-viewer-btn jp");
        btn.set_inner_html(&render_html(&v.kanji, &data.furi));
        btn.set_attribute("style", "font-size:1.5em; font-weight:800; line-height:1.2").ok();
        let v_for_view = v.clone();
        add_listener(&btn, "click", move |_| {
            VIEWER_VOCAB.with(|x| *x.borrow_mut() = Some(v_for_view.clone()));
            render_viewer_layer();
        });
        title_row.append_child(&btn).ok();
        let badge = el_class("span", "status-badge");
        let st = PROGRESS.with(|p| p.borrow().vocab_status.get(&v.kanji).cloned().unwrap_or("new".to_string()));
        badge.set_class_name(&format!("status-badge status-{}", st));
        badge.set_text_content(Some(&st));
        title_row.append_child(&badge).ok();
        card.append_child(&title_row).ok();
        let rp = el_class("p", "reading");
        rp.set_text_content(Some(&format!("{} ", v.kana)));
        let rs = el("span"); rs.set_class_name("romaji"); rs.set_text_content(Some(&v.romaji));
        rp.append_child(&rs).ok();
        card.append_child(&rp).ok();
        let mp = el("p"); mp.set_text_content(Some(&v.meaning));
        card.append_child(&mp).ok();
        let ex = el_class("div", "example");
        let ex_inner = el_class("div", "jp");
        ex_inner.set_inner_html(&render_html(&v.example, &data.furi));
        ex.append_child(&ex_inner).ok();
        card.append_child(&ex).ok();
        let acts = el_class("div", "actions");
        let kana_for_speak = v.kana.clone();
        let ex_for_speak = v.example.clone();
        let sb1 = make_btn("🔊 讀單字", "");
        add_listener(&sb1, "click", move |_| speak_jp(&kana_for_speak));
        acts.append_child(&sb1).ok();
        let sb2 = make_btn("🔊 讀例句", "");
        add_listener(&sb2, "click", move |_| speak_jp(&ex_for_speak));
        acts.append_child(&sb2).ok();
        for (label, stt) in [("未開始","new"),("學習中","learning"),("已熟","mastered")] {
            let v_owned = v.clone();
            let b = make_btn(label, "");
            add_listener(&b, "click", move |_| {
                PROGRESS.with(|p| { p.borrow_mut().vocab_status.insert(v_owned.kanji.clone(), stt.to_string()); });
                save_progress();
                render_main();
            });
            acts.append_child(&b).ok();
        }
        card.append_child(&acts).ok();
        grid.append_child(&card).ok();
    }
    parent.append_child(&grid).ok();
}

fn render_plan(parent: &Element) {
    let h2 = el("h2"); h2.set_text_content(Some("Part 7｜30日溫習計劃"));
    parent.append_child(&h2).ok();
    let note = el_class("div", "section-note");
    note.set_text_content(Some("每日 20 分鐘就掂。記住唔好由第一日死背到尾，溫到第 3 日就返炒第 1-2 日嘅字。"));
    parent.append_child(&note).ok();
    let plan: Vec<(&str, &str, Vec<&str>)> = vec![
        ("Day 1-3", "基礎 + 條件", vec!["五段 / 一段 / 不規則動詞變化", "〜と思う / と言う / なら / たら / ば / と"]),
        ("Day 4-6", "時間 + 原因", vec!["〜時 / 間 / 間に / 前に / 後で / てから", "〜ので / から / のに / ても / ために / ように"]),
        ("Day 7-9", "推量 + 様態", vec!["〜でしょう / かもしれない / はずだ / ようだ / みたいだ / らしい", "〜そうだ（様態/伝聞）"]),
        ("Day 10-12", "て形進階", vec!["〜ている / てある / ておく / てしまう / てみる", "〜てくれる / てもらう / てあげる / てください"]),
        ("Day 13-15", "比較 + 數量", vec!["〜より / ほど〜ない / ば〜ほど / くらい", "〜ずつ / 以内 / 以上 / 以下 / 以外"]),
        ("Day 16-18", "使役被動", vec!["〜させる / させてください / られる（受身/可能）", "〜てほしい / たい / たがる / ほしい"]),
        ("Day 19-21", "疑問 + 列表", vec!["〜かどうか / か〜か / 疑問詞+か", "〜たり〜たり / とか〜とか / し〜し / だけ / しか〜ない"]),
        ("Day 22-24", "變化 + 體言", vec!["〜始める / 終わる / 続ける / 出す", "〜まま / 途中 / 中 / ようにする / ようになる"]),
        ("Day 25-27", "敬語 + 情境", vec!["お大事に / お疲れ様 / いただく / ごちそうさま", "おわび申し上げます / のに / んですが"]),
        ("Day 28-30", "總複習 + 模擬試", vec!["混淆比較全清", "Quiz 100 題 + 單字 SRS 過 347"]),
    ];
    let grid = el_class("div", "grid");
    for (day, theme, items) in plan {
        let card = el_class("div", "card");
        let title_row = el_class("div", "grammar-title");
        let h3 = el("h3"); h3.set_text_content(Some(day));
        title_row.append_child(&h3).ok();
        let tag = el_class("span", "tag"); tag.set_text_content(Some(theme));
        title_row.append_child(&tag).ok();
        card.append_child(&title_row).ok();
        let ol = el("ol");
        for it in items {
            let li = el_class("li", "jp");
            li.set_text_content(Some(it));
            ol.append_child(&li).ok();
        }
        card.append_child(&ol).ok();
        grid.append_child(&card).ok();
    }
    parent.append_child(&grid).ok();
}

fn render_viewer_layer() {
    let v = VIEWER_VOCAB.with(|x| x.borrow().clone());
    if let Some(existing) = document().get_element_by_id("viewer-layer") {
        existing.remove();
    }
    if let Some(vocab) = v {
        let data = DATA.with(|d| d.borrow().clone());
        let furi = data.as_ref().map(|d| d.furi.clone()).unwrap_or_default();
        let backdrop = el_class("div", "viewer-backdrop");
        backdrop.set_id("viewer-layer");
        add_listener(&backdrop, "click", |_| {
            VIEWER_VOCAB.with(|x| *x.borrow_mut() = None);
            render_viewer_layer();
        });
        let card = el_class("div", "viewer-card");
        let stop_cb = Closure::wrap(Box::new(|e: Event| { e.stop_propagation(); }) as Box<dyn FnMut(Event)>);
        card.add_event_listener_with_callback("click", stop_cb.as_ref().unchecked_ref()).unwrap();
        stop_cb.forget();
        let close = el_class("button", "viewer-close");
        close.set_text_content(Some("✕"));
        add_listener(&close, "click", |_| {
            VIEWER_VOCAB.with(|x| *x.borrow_mut() = None);
            render_viewer_layer();
        });
        card.append_child(&close).ok();
        let kanji_d = el_class("div", "viewer-kanji jp");
        kanji_d.set_inner_html(&render_html(&vocab.kanji, &furi));
        card.append_child(&kanji_d).ok();
        let kana_d = el_class("div", "viewer-kana jp");
        kana_d.set_text_content(Some(&vocab.kana));
        card.append_child(&kana_d).ok();
        let romaji_d = el_class("div", "viewer-romaji");
        romaji_d.set_text_content(Some(&vocab.romaji));
        card.append_child(&romaji_d).ok();
        let meaning_d = el_class("div", "viewer-meaning");
        meaning_d.set_text_content(Some(&vocab.meaning));
        card.append_child(&meaning_d).ok();
        let example_d = el_class("div", "viewer-example jp");
        example_d.set_inner_html(&render_html(&vocab.example, &furi));
        card.append_child(&example_d).ok();
        let acts = el_class("div", "viewer-actions");
        let kana_for_speak = vocab.kana.clone();
        let ex_for_speak = vocab.example.clone();
        let sb1 = make_btn("🔊 讀單字", "speak-btn");
        add_listener(&sb1, "click", move |_| speak_jp(&kana_for_speak));
        acts.append_child(&sb1).ok();
        let sb2 = make_btn("🔊 讀例句", "speak-btn");
        add_listener(&sb2, "click", move |_| speak_jp(&ex_for_speak));
        acts.append_child(&sb2).ok();
        card.append_child(&acts).ok();
        backdrop.append_child(&card).ok();
        if let Some(body) = document().body() {
            body.append_child(&backdrop).ok();
        }
    }
}

// ============================================================
// NEW SECTIONS: SRS / JLPT Mock / Kanji Dictionary
// ============================================================

/// Helper: build an <h2> with given text.
fn h2(text: &str) -> Element {
    let e = el("h2"); e.set_text_content(Some(text)); e
}

/// Helper: build a paragraph with muted class.
fn muted_p(text: &str) -> Element {
    let p = el_class("p", "muted"); p.set_text_content(Some(text)); p
}

// ---------- SRS Review ----------
//
// Builds the SRS section.  Aggregates ALL vocab (N4 + N2 + N1) plus all kanji
// (N1) into one big pool.  A card is "due" if its SRS state.due_day <= today.
// We initialise any unseen entry lazily on first review.

fn srs_pool() -> Vec<(String, String, String, String)> {
    // returns (category, key, kanji/word, meaning)
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return Vec::new() };
    let mut pool: Vec<(String, String, String, String)> = Vec::new();
    for v in &data.vocab_n4 {
        pool.push(("vocab_n4".into(), v.kanji.clone(), v.kanji.clone(), v.meaning.clone()));
    }
    for v in &data.vocab_n2 {
        pool.push(("vocab_n2".into(), v.kanji.clone(), v.kanji.clone(), v.meaning.clone()));
    }
    for v in &data.vocab_n1 {
        pool.push(("vocab_n1".into(), v.kanji.clone(), v.kanji.clone(), v.meaning.clone()));
    }
    for k in &data.kanji_n1 {
        // For kanji, use first example as meaning hint, or leave blank.
        let meaning = k.examples.first().cloned().unwrap_or_default();
        pool.push(("kanji_n1".into(), k.kanji.clone(), k.kanji.clone(), meaning));
    }
    pool
}

/// Build a session of up to 20 due cards, picked randomly from due items.
/// If no cards are due yet, surfaces "new" cards up to 20.
fn build_srs_session() {
    let pool = srs_pool();
    if pool.is_empty() { return; }
    let today = srs::today();
    let state_map = PROGRESS.with(|p| p.borrow().srs_state.clone());
    let mut due: Vec<(String, String, String, String)> = Vec::new();
    let mut new_cards: Vec<(String, String, String, String)> = Vec::new();
    for (cat, key, kanji, meaning) in pool {
        let id = format!("{}:{}", cat, key);
        match state_map.get(&id) {
            Some(s) if srs::is_due(s, today) => due.push((cat, key, kanji, meaning)),
            None => new_cards.push((cat, key, kanji, meaning)),
            _ => {}
        }
    }
    // Shuffle each, take 20
    shuffle_vec(&mut due);
    shuffle_vec(&mut new_cards);
    let mut combined = due;
    combined.extend(new_cards.into_iter().take(20 - combined.len().min(20)));
    combined.truncate(20);
    let keys: Vec<String> = combined.iter().map(|(c,k,_,_)| format!("{}:{}", c, k)).collect();
    SRS_SESSION.with(|s| *s.borrow_mut() = (keys.clone(), 0));
    if let Some(first) = combined.first().cloned() {
        SRS_CURRENT.with(|c| *c.borrow_mut() = Some(first));
    } else {
        SRS_CURRENT.with(|c| *c.borrow_mut() = None);
    }
}

fn shuffle_vec<T>(v: &mut Vec<T>) {
    for i in (1..v.len()).rev() {
        let r = js_sys::Math::random() * (i + 1) as f64;
        let j = r as usize;
        v.swap(i, j);
    }
}

fn render_srs(parent: &Element) {
    let _data = DATA.with(|d| d.borrow().clone());
    let _data = match _data { Some(d) => d, None => return };
    parent.append_child(&h2("SRS 溫習 · 智能間隔重複")).ok();
    parent.append_child(&muted_p("撳「開始」抽出今日要溫嘅 vocab / kanji，再撳 4 個評分掣 (Again / Hard / Good / Easy) 自動排下次時間。")).ok();

    // Algorithm switcher + exam date
    let toolbar = el_class("div", "srs-toolbar");
    let algo_label = el_class("span", "muted");
    algo_label.set_text_content(Some("算法:"));
    toolbar.append_child(&algo_label).ok();
    let cur_algo = PROGRESS.with(|p| p.borrow().srs_algo.clone());
    for (id, lbl) in [("fsrs","FSRS v4"),("sm2","SM-2"),("leitner","Leitner")] {
        let b = el("button");
        b.set_text_content(Some(lbl));
        let id_owned = id.to_string();
        if cur_algo == id { b.set_class_name("on"); }
        add_listener(&b, "click", move |_| {
            PROGRESS.with(|p| p.borrow_mut().srs_algo = id_owned.clone());
            save_progress();
            render_main();
        });
        toolbar.append_child(&b).ok();
    }
    parent.append_child(&toolbar).ok();

    // Stats summary
    let total = srs_pool().len();
    let today = srs::today();
    let state_map = PROGRESS.with(|p| p.borrow().srs_state.clone());
    let mut due_count = 0usize;
    let mut new_count = 0usize;
    let mut mature_count = 0usize;
    let mut total_retention = 0.0f32;
    let mut n = 0;
    for (_cat, key, _kanji, _meaning) in srs_pool() {
        let id = format!("{}:{}", _cat, key);
        if let Some(s) = state_map.get(&id) {
            if srs::is_due(s, today) { due_count += 1; }
            if s.reps >= 5 && s.interval >= 21.0 { mature_count += 1; }
            total_retention += srs::retention(s, today);
            n += 1;
        } else {
            new_count += 1;
        }
    }
    let avg_ret = if n > 0 { (total_retention / n as f32) * 100.0 } else { 0.0 };
    let streak = PROGRESS.with(|p| p.borrow().streak);

    let stats = el_class("div", "srs-stats");
    for (val, lbl) in [
        (total.to_string(),"總卡數"),
        (due_count.to_string(),"今日到期"),
        (new_count.to_string(),"全新"),
        (mature_count.to_string(),"已熟 ≥21d"),
        (format!("{:.0}%", avg_ret),"平均留記率"),
        (streak.to_string(),"連續日"),
    ] {
        let s = el_class("div", "stat");
        let b = el("b"); b.set_text_content(Some(&val));
        let sp = el_class("span","muted"); sp.set_text_content(Some(lbl));
        s.append_child(&b).ok(); s.append_child(&sp).ok();
        stats.append_child(&s).ok();
    }
    parent.append_child(&stats).ok();

    // Start session button
    let actions = el_class("div", "actions");
    let start_btn = make_btn("🚀 開始溫書 (抽 20 張)", "btn primary");
    add_listener(&start_btn, "click", |_| {
        build_srs_session();
        render_main();
    });
    actions.append_child(&start_btn).ok();
    let all_btn = make_btn("📋 列出全部 SRS 狀態", "btn");
    add_listener(&all_btn, "click", |_| {
        set_section("srs");
        // This will re-render the section, but we want the LIST view.  Toggle to "list" mode via a state flag:
        SRS_CURRENT.with(|c| *c.borrow_mut() = None); // session already empty if not started
        render_main();
    });
    actions.append_child(&all_btn).ok();
    parent.append_child(&actions).ok();

    // Card review UI
    let session = SRS_SESSION.with(|s| s.borrow().clone());
    if session.0.is_empty() {
        let note = el_class("p", "muted");
        note.set_text_content(Some("撳上面「開始」就會有卡顯示。"));
        parent.append_child(&note).ok();
    } else {
        let cur = SRS_CURRENT.with(|c| c.borrow().clone());
        let idx = session.1;
        let total = session.0.len();
        let card_box = el_class("div", "card srs-card");
        let meta = el_class("p", "muted");
        meta.set_text_content(Some(&format!("第 {} / {} 張", idx + 1, total)));
        card_box.append_child(&meta).ok();
        if let Some((cat, _key, kanji, meaning)) = cur {
            let cat_tag = el_class("span", "tag");
            cat_tag.set_text_content(Some(&cat));
            card_box.append_child(&cat_tag).ok();
            let big = el_class("div", "big jp");
            big.set_text_content(Some(&kanji));
            card_box.append_child(&big).ok();
            // Show meaning
            if !meaning.is_empty() {
                let tr = el_class("p", "muted");
                tr.set_text_content(Some(&meaning));
                card_box.append_child(&tr).ok();
            }
            // TTS button
            let speak_btn = make_btn("🔊 讀", "speak-btn");
            let kanji_for_speak = kanji.clone();
            add_listener(&speak_btn, "click", move |_| speak_jp(&kanji_for_speak));
            card_box.append_child(&speak_btn).ok();
            // 4 rating buttons
            let rates = el_class("div", "srs-rates");
            for (rating, lbl, cls) in [
                (1u32, "❌ Again", "rate-again"),
                (2u32, "😣 Hard", "rate-hard"),
                (3u32, "✅ Good", "rate-good"),
                (4u32, "⚡ Easy", "rate-easy"),
            ] {
                let b = el_class("button", cls);
                b.set_text_content(Some(lbl));
                let cat_owned = cat.clone();
                let key_owned = session.0[idx].clone();
                add_listener(&b, "click", move |_| {
                    rate_current(&cat_owned, &key_owned, rating);
                });
                rates.append_child(&b).ok();
            }
            card_box.append_child(&rates).ok();
        }
        parent.append_child(&card_box).ok();
    }

    // Anki export button
    let export_btn = make_btn("📥 匯出 Anki (.txt)", "btn");
    add_listener(&export_btn, "click", |_| {
        export_anki_txt();
    });
    let exp_row = el_class("div", "actions");
    exp_row.append_child(&export_btn).ok();
    parent.append_child(&exp_row).ok();
}

fn rate_current(cat: &str, full_key: &str, rating: u32) {
    let r = match Rating::from_u32(rating) { Some(x) => x, None => return };
    let today = srs::today();
    let algo = PROGRESS.with(|p| p.borrow().srs_algo.clone());
    PROGRESS.with(|p| {
        let mut pp = p.borrow_mut();
        let entry = pp.srs_state.entry(full_key.to_string()).or_insert_with(|| SrsState::new_card(&algo, today));
        // ensure algo matches current setting (if user switched algorithms, adopt new)
        entry.algo = algo.clone();
        srs::review(entry, r, today);
        // Update streak
        if pp.last_review_day != today {
            if pp.last_review_day == today - 1 {
                pp.streak += 1;
            } else {
                pp.streak = 1;
            }
            pp.last_review_day = today;
        }
    });
    save_progress();
    // advance to next card
    let mut session = SRS_SESSION.with(|s| s.borrow_mut().clone());
    if session.1 + 1 < session.0.len() {
        session.1 += 1;
        let next_key = session.0[session.1].clone();
        SRS_SESSION.with(|s| *s.borrow_mut() = session);
        // populate SRS_CURRENT for the new index
        let pool = srs_pool();
        let new_cur = pool.into_iter().find(|(c,k,_,_)| format!("{}:{}", c, k) == next_key);
        SRS_CURRENT.with(|c| *c.borrow_mut() = new_cur);
    } else {
        // session complete
        SRS_SESSION.with(|s| *s.borrow_mut() = (Vec::new(), 0));
        SRS_CURRENT.with(|c| *c.borrow_mut() = None);
    }
    render_main();
}

fn export_anki_txt() {
    // Build a TSV (Anki-friendly): kanji\tkanna\tmeaning\tlevel
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let state_map = PROGRESS.with(|p| p.borrow().srs_state.clone());
    let mut lines: Vec<String> = vec!["kanji\tkana\tmeaning\tlevel\tinterval\treps".to_string()];
    let mut add_vocab = |cat: &str, list: &Vec<Vocab>| {
        for v in list {
            if v.kanji.is_empty() { continue; }
            let key = format!("{}:{}", cat, v.kanji);
            let (interval, reps) = match state_map.get(&key) {
                Some(s) => (format!("{:.1}", s.interval), s.reps.to_string()),
                None => ("0.0".into(), "0".into()),
            };
            lines.push(format!("{}\t{}\t{}\t{}\t{}\t{}",
                v.kanji, v.kana, v.meaning, v.cat, interval, reps));
        }
    };
    add_vocab("vocab_n4", &data.vocab_n4);
    add_vocab("vocab_n2", &data.vocab_n2);
    add_vocab("vocab_n1", &data.vocab_n1);
    for k in &data.kanji_n1 {
        let key = format!("kanji_n1:{}", k.kanji);
        let (interval, reps) = match state_map.get(&key) {
            Some(s) => (format!("{:.1}", s.interval), s.reps.to_string()),
            None => ("0.0".into(), "0".into()),
        };
        let meaning = k.examples.first().cloned().unwrap_or_default();
        lines.push(format!("{}\t{}\t{}\tN1\t{}\t{}", k.kanji, "", meaning, interval, reps));
    }
    let body = lines.join("\n");
    download_file("anki_export.txt", &body, "text/plain;charset=utf-8");
    if let Some(w) = web_sys::window() {
        w.alert_with_message("Anki .txt 已下載。 用 Anki 開 import (separator: Tab)。");
    }
}

fn download_file(name: &str, content: &str, _mime: &str) {
    // Use a data URI for portability — avoids Blob/URL.createObjectURL dependencies
    // and works on every modern browser.
    if let Some(w) = web_sys::window() {
        if let Some(doc) = w.document() {
            let encoded = js_sys::encode_uri_component(content);
            let href = format!("data:text/plain;charset=utf-8,{}", encoded.as_string().unwrap_or_default());
            if let Ok(a) = doc.create_element("a") {
                a.set_attribute("href", &href).ok();
                a.set_attribute("download", name).ok();
                a.set_attribute("style", "display:none").ok();
                if let Some(b) = doc.body() {
                    b.append_child(&a).ok();
                }
                let a_html: web_sys::HtmlAnchorElement = a.clone().unchecked_into();
                a_html.click();
                a.remove();
            }
        }
    }
}

// ---------- JLPT Mock Exam ----------
//
// Uses grammar_n1_quiz.json (328 questions).  Picks 25 random ones for a
// 60-minute timed exam.  Displays one question at a time, tracks score, and
// shows a final summary when time runs out or the user clicks 交卷.

fn start_mock_exam() {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let total_q = data.mock_questions_n1.len();
    if total_q == 0 {
        if let Some(w) = web_sys::window() {
            w.alert_with_message("Mock 題目未載入。請確保 public/data/grammar_n1_quiz.json 存在。");
        }
        return;
    }
    let n = 25.min(total_q);
    let mut order: Vec<usize> = (0..total_q).collect();
    shuffle_vec(&mut order);
    order.truncate(n);
    MOCK_STATE.with(|m| *m.borrow_mut() = MockState {
        order,
        idx: 0,
        picked: None,
        revealed: false,
        correct: 0,
        total: n,
        time_left: 60 * 60,
        running: true,
    });
    start_mock_timer();
}

fn start_mock_timer() {
    // Tick every second using setInterval; stored as i32 handle via closure.
    let cb = Closure::wrap(Box::new(move || {
        let mut done = false;
        MOCK_STATE.with(|m| {
            let mut mm = m.borrow_mut();
            if !mm.running { return; }
            mm.time_left -= 1;
            if mm.time_left <= 0 {
                mm.time_left = 0;
                mm.running = false;
                done = true;
            }
        });
        if done {
            if let Some(w) = web_sys::window() {
                w.alert_with_message("時間到！自動交卷。");
            }
        }
        render_main();
    }) as Box<dyn FnMut()>);
    if let Some(w) = web_sys::window() {
        let _ = w.set_interval_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 1000);
    }
    cb.forget();
}

fn render_mock(parent: &Element) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let m = MOCK_STATE.with(|s| s.borrow().clone());

    parent.append_child(&h2("JLPT Mock · 限時模擬試")).ok();

    if !m.running && m.idx == 0 && m.time_left == 60 * 60 {
        // not started
        parent.append_child(&muted_p("考 N1 grammar 為例：隨機抽 25 題，限時 60 分鐘，做完自動計分。")).ok();
        let start_btn = make_btn("🚀 開考", "btn primary");
        add_listener(&start_btn, "click", |_| {
            start_mock_exam();
            render_main();
        });
        parent.append_child(&start_btn).ok();
        return;
    }

    if !m.running {
        // finished (either completed all questions, hit 0 time, or submitted early) — show results
        render_mock_results(parent, &m);
        return;
    }

    // Active exam
    let minutes = m.time_left / 60;
    let seconds = m.time_left % 60;
    let timer = el_class("div", "mock-timer");
    timer.set_text_content(Some(&format!("⏱ 剩餘 {:02}:{:02}", minutes, seconds)));
    parent.append_child(&timer).ok();
    let progress = el_class("p", "muted");
    progress.set_text_content(Some(&format!("第 {} / {} 題 · 已答對 {} 題", m.idx + 1, m.total, m.correct)));
    parent.append_child(&progress).ok();

    if m.idx < m.order.len() {
        let q_idx = m.order[m.idx];
        if q_idx < data.mock_questions_n1.len() {
            let q = &data.mock_questions_n1[q_idx];
            let card = el_class("div", "card quiz");
            let qh = el_class("h3", "jp");
            qh.set_inner_html(&q.q);
            card.append_child(&qh).ok();
            for (di, opt) in q.options.iter().enumerate() {
                let btn = el_class("button", "option");
                btn.set_text_content(Some(&format!("{}. {}", (b'A' + di as u8) as char, opt)));
                if m.revealed {
                    if di == q.answer {
                        btn.set_class_name("option correct");
                    } else if m.picked == Some(di) {
                        btn.set_class_name("option wrong");
                    }
                    let be: web_sys::HtmlButtonElement = btn.clone().unchecked_into();
                    be.set_disabled(true);
                }
                let di_owned = di;
                let q_ans = q.answer;
                add_listener(&btn, "click", move |_| {
                    MOCK_STATE.with(|mm| {
                        let mut mm = mm.borrow_mut();
                        if mm.revealed { return; }
                        mm.picked = Some(di_owned);
                        mm.revealed = true;
                        if di_owned == q_ans { mm.correct += 1; }
                    });
                    render_main();
                });
                card.append_child(&btn).ok();
            }
            if m.revealed {
                let next_btn = make_btn("下一題", "");
                add_listener(&next_btn, "click", |_| {
                    MOCK_STATE.with(|mm| {
                        let mut mm = mm.borrow_mut();
                        mm.idx += 1;
                        mm.picked = None;
                        mm.revealed = false;
                        if mm.idx >= mm.total { mm.running = false; }
                    });
                    render_main();
                });
                card.append_child(&next_btn).ok();
            }
            parent.append_child(&card).ok();
        }
    }

    // 交卷 (submit early)
    let submit = make_btn("📤 提早交卷", "");
    add_listener(&submit, "click", |_| {
        MOCK_STATE.with(|mm| mm.borrow_mut().running = false);
        render_main();
    });
    parent.append_child(&submit).ok();
}

fn render_mock_results(parent: &Element, m: &MockState) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    let card = el_class("div", "card");
    let h3 = el("h3");
    let pct = if m.total > 0 { m.correct * 100 / m.total } else { 0 };
    h3.set_text_content(Some(&format!("成績：{} / {} ({}%)", m.correct, m.total, pct)));
    card.append_child(&h3).ok();
    let note = el("p");
    note.set_text_content(Some(match pct {
        0..=39 => "加油！重溫文法卡再嚟。",
        40..=59 => "中等，再溫吓基礎應該合格。",
        60..=79 => "合格！可以考 N1。",
        _ => "高分！可以挑戰更難。",
    }));
    card.append_child(&note).ok();
    let restart = make_btn("🔁 再考一次", "btn primary");
    add_listener(&restart, "click", |_| {
        start_mock_exam();
        render_main();
    });
    card.append_child(&restart).ok();
    parent.append_child(&card).ok();

    // Review wrong answers (if any)
    let mut wrong: Vec<(usize, usize)> = Vec::new(); // (idx, picked)
    MOCK_STATE.with(|mm| {
        // wrong entries tracked by comparing revealed.picked to q.answer
        // We don't store full per-q state, so we just iterate and show
        // answers (no per-question wrong marker).  Show full answer key instead.
    });
    let _ = wrong;
    let review_h = el("h3");
    review_h.set_text_content(Some("📋 答案重看"));
    parent.append_child(&review_h).ok();
    for (i, &q_idx) in m.order.iter().enumerate() {
        if q_idx >= data.mock_questions_n1.len() { continue; }
        let q = &data.mock_questions_n1[q_idx];
        let line = el_class("div", "card");
        line.set_attribute("style", "margin-bottom:8px; padding:12px").ok();
        let p = el_class("p", "jp");
        p.set_inner_html(&format!("#{} {}", i + 1, q.q));
        line.append_child(&p).ok();
        let ans = el_class("p", "muted");
        ans.set_text_content(Some(&format!("答案: {}. {}",
            (b'A' + q.answer as u8) as char, q.options[q.answer])));
        line.append_child(&ans).ok();
        parent.append_child(&line).ok();
    }
}

// ---------- Kanji Dictionary ----------
//
// Searches kanji_n1.json (349 entries).  Click any kanji in other sections
// to jump here with a search pre-filled.

fn render_kanji(parent: &Element) {
    let data = DATA.with(|d| d.borrow().clone());
    let data = match data { Some(d) => d, None => return };
    parent.append_child(&h2("漢字字典 · N1 漢字 917 用例")).ok();
    parent.append_child(&muted_p("輸入漢字 / 假名 / 例句 keyword 搜尋。撳漢字即查例句。")).ok();

    // Search input
    let search = el("input");
    {
        let inp: HtmlInputElement = search.clone().unchecked_into();
        inp.set_class_name("search");
        inp.set_placeholder("搜尋漢字 / 例句...");
        let cur = KANJI_SEARCH.with(|s| s.borrow().clone());
        inp.set_value(&cur);
        let cb = Closure::wrap(Box::new(move |e: Event| {
            let v = e.target().unwrap().unchecked_into::<HtmlInputElement>().value();
            KANJI_SEARCH.with(|s| *s.borrow_mut() = v);
            render_main();
        }) as Box<dyn FnMut(Event)>);
        search.add_event_listener_with_callback("input", cb.as_ref().unchecked_ref()).unwrap();
        cb.forget();
    }
    parent.append_child(&search).ok();

    let q = KANJI_SEARCH.with(|s| s.borrow().to_lowercase());
    let grid = el_class("div", "kanji-grid");
    let mut shown = 0;
    for k in &data.kanji_n1 {
        if !q.is_empty() {
            let in_kanji = k.kanji.contains(&q);
            let in_examples = k.examples.iter().any(|e| e.to_lowercase().contains(&q));
            if !in_kanji && !in_examples { continue; }
        }
        let card = el_class("div", "kanji-card");
        let big = el_class("div", "kanji-big");
        big.set_text_content(Some(&k.kanji));
        card.append_child(&big).ok();
        for ex in &k.examples {
            let p = el_class("p", "jp muted");
            p.set_inner_html(ex);
            card.append_child(&p).ok();
        }
        // Click to copy + speak
        let kanji_clone = k.kanji.clone();
        add_listener(&card, "click", move |_| {
            speak_jp(&kanji_clone);
        });
        grid.append_child(&card).ok();
        shown += 1;
        if shown >= 60 { break; } // limit per page
    }
    parent.append_child(&grid).ok();
    let note = el_class("p", "muted");
    note.set_text_content(Some(&format!("顯示 {} 個 / 共 {} 個漢字", shown.min(60), data.kanji_n1.len())));
    parent.append_child(&note).ok();
}

pub fn mount() {
    // load progress
    let p: Progress = gloo_storage::LocalStorage::get("jlpt_n4_rust_progress_v1").unwrap_or_else(|_| Progress {
        done: Vec::new(),
        fav: Vec::new(),
        vocab_status: HashMap::new(),
        last_vocab_q: None,
        quiz_score: (0, 0),
        theme: "light".to_string(),
        fontsize: "md".to_string(),
        show_furigana: true,
        srs_algo: "fsrs".to_string(),
        srs_state: HashMap::new(),
        target_level: "N2".to_string(),
        exam_date: String::new(),
        streak: 0,
        last_review_day: 0,
    });
    PROGRESS.with(|pp| *pp.borrow_mut() = p);
    apply_html_attrs();

    // build app shell
    if let Some(body) = document().body() {
        // Remove only the original root <div id="root"> (or any other children),
        // but keep <link rel="stylesheet"> elements that live in <body>.
        let mut to_remove: Vec<web_sys::Node> = Vec::new();
        let children = body.children();
        for i in 0..children.length() {
                if let Some(c) = children.item(i) {
                    let tag = c.node_name().to_lowercase();
                    if tag != "link" && tag != "style" && tag != "script" {
                        to_remove.push(c.into());
                    }
                }
        }
        for n in to_remove.iter() { body.remove_child(n).ok(); }
        let app = el_class("div", "app");
        let side = el("aside"); side.set_id("side");
        app.append_child(&side).ok();
        let main = el("main");
        let main_content = el("div"); main_content.set_id("main-content");
        main.append_child(&main_content).ok();
        app.append_child(&main).ok();
        body.append_child(&app).ok();
    }

    // load data async
    wasm_bindgen_futures::spawn_local(async {
        match crate::data_loader::load_all().await {
            Ok(d) => {
                DATA.with(|dd| *dd.borrow_mut() = Some(d));
                // init quiz order
                let total = DATA.with(|d| d.borrow().as_ref().map(|x| x.questions.len()).unwrap_or(0));
                if total > 0 {
                    let mut v: Vec<usize> = (0..total).collect();
                    for i in (1..v.len()).rev() {
                        let r = js_sys::Math::random() * (i + 1) as f64;
                        let j = r as usize;
                        v.swap(i, j);
                    }
                    QUIZ_ORDER.with(|o| *o.borrow_mut() = v);
                }
                render_full();
            }
            Err(e) => {
                if let Some(body) = document().body() {
                    body.set_inner_html(&format!("<main><h1>Error</h1><p>{}</p></main>", e));
                }
            }
        }
    });
}
