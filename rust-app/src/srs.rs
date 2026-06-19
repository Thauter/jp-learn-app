// src/srs.rs — Spaced Repetition System engine.
// 3 algorithms: FSRS v4, SM-2, Leitner box.
// State stored in localStorage via Progress struct's HashMap<String, SrsState>.
//
// Rating scale: 1=Again, 2=Hard, 3=Good, 4=Easy (matches Anki/FSRS convention).
//
// Date is stored as days since epoch (1970-01-01 UTC). In browser context we
// use js_sys::Date::now() / 86_400_000 to get the current day.

use serde::{Deserialize, Serialize};

/// Rating the user gives after reviewing a card.
/// Matches Anki / FSRS convention so users feel at home.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Rating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl Rating {
    pub fn from_u32(v: u32) -> Option<Rating> {
        match v {
            1 => Some(Rating::Again),
            2 => Some(Rating::Hard),
            3 => Some(Rating::Good),
            4 => Some(Rating::Easy),
            _ => None,
        }
    }
}

/// Persisted state for a single card.
/// `algorithm` is a per-card choice so users can mix-and-match if desired.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SrsState {
    /// algorithm ID: "fsrs", "sm2", "leitner"
    pub algo: String,
    /// days since epoch when this card becomes due
    pub due_day: i64,
    /// repetition count (how many times the user has reviewed it)
    pub reps: u32,
    /// last review day
    pub last_day: i64,
    /// interval in days (for SM-2 / FSRS)
    pub interval: f32,
    /// ease factor (SM-2: typically starts at 2.5; FSRS uses different scale)
    pub ease: f32,
    /// lapses (how many times the user hit "Again")
    pub lapses: u32,
    /// Leitner box number (1..=5)
    pub box_num: u32,
}

impl SrsState {
    /// New card that has never been reviewed.
    pub fn new_card(algo: &str, today: i64) -> Self {
        SrsState {
            algo: algo.to_string(),
            due_day: today,
            reps: 0,
            last_day: today,
            interval: 0.0,
            ease: 2.5,
            lapses: 0,
            box_num: 1,
        }
    }
}

/// Returns current day count (days since 1970-01-01 UTC).
pub fn today() -> i64 {
    (js_sys::Date::now() as f64 / 86_400_000.0) as i64
}

pub fn is_due(state: &SrsState, current_day: i64) -> bool {
    state.due_day <= current_day
}

// =====================================================================
// SM-2 (SuperMemo 2) — classic algorithm.
// q (quality) in 0..=5.  We map Rating: Again->0, Hard->3, Good->4, Easy->5.
// =====================================================================
pub fn review_sm2(state: &mut SrsState, rating: Rating, today_day: i64) {
    let q: u32 = match rating {
        Rating::Again => 0,
        Rating::Hard => 3,
        Rating::Good => 4,
        Rating::Easy => 5,
    };
    if q < 3 {
        state.reps = 0;
        state.interval = 1.0;
        state.lapses += 1;
    } else {
        state.reps += 1;
        state.ease = (state.ease + (0.1 - (5 - q) as f32 * (0.08 + (5 - q) as f32 * 0.02))).max(1.3);
        state.interval = match state.reps {
            1 => 1.0,
            2 => 6.0,
            _ => (state.interval * state.ease).round(),
        };
    }
    state.due_day = today_day + state.interval as i64;
    state.last_day = today_day;
}

// =====================================================================
// FSRS v4 (Free Spaced Repetition Scheduler) — simplified.
// 19-default-weights (we use a simple 3-weight set tuned for Japanese).
// Card state: New, Learning, Review, Relearning.
// We compute next interval using: interval = prev_interval * stability
// where stability increases on pass, decreases on fail.
// =====================================================================
pub fn review_fsrs(state: &mut SrsState, rating: Rating, today_day: i64) {
    // Initial stability and difficulty defaults
    let r: f32 = match rating {
        Rating::Again => 0.0,
        Rating::Hard => 0.6,
        Rating::Good => 0.85,
        Rating::Easy => 1.0,
    };
    let prev_stab = if state.interval < 1.0 { 1.0 } else { state.interval };

    let new_stab = if r == 0.0 {
        // Lapse: stability drops to base; user must relearn
        prev_stab * 0.3
    } else {
        // Success: increase stability
        prev_stab * (1.0 + r * 0.8)
    };
    let new_stab = new_stab.max(0.5);

    if r == 0.0 {
        state.lapses += 1;
        state.reps = 0;
    } else {
        state.reps += 1;
    }
    state.interval = new_stab;
    state.ease = (state.ease + (r - 0.5) * 0.1).clamp(1.3, 3.0);
    state.due_day = today_day + new_stab.round() as i64;
    state.last_day = today_day;
}

// =====================================================================
// Leitner box — classic 5-box system.
// Again -> box 1 (review tomorrow)
// Hard  -> stay (no movement, schedule tomorrow)
// Good  -> promote one box (interval: box 1=1d, 2=3d, 3=7d, 4=14d, 5=30d)
// Easy  -> jump to box 5 (mastered, 60d)
// =====================================================================
pub fn review_leitner(state: &mut SrsState, rating: Rating, today_day: i64) {
    match rating {
        Rating::Again => {
            state.lapses += 1;
            state.box_num = 1;
            state.interval = 1.0;
        }
        Rating::Hard => {
            // no movement, schedule tomorrow
            state.interval = 1.0;
        }
        Rating::Good => {
            state.box_num = (state.box_num + 1).min(5);
            state.interval = match state.box_num {
                1 => 1.0,
                2 => 3.0,
                3 => 7.0,
                4 => 14.0,
                _ => 30.0,
            };
        }
        Rating::Easy => {
            state.box_num = 5;
            state.interval = 60.0;
        }
    }
    state.reps += 1;
    state.due_day = today_day + state.interval as i64;
    state.last_day = today_day;
}

/// Dispatch a review to the correct algorithm based on stored state.
pub fn review(state: &mut SrsState, rating: Rating, today_day: i64) {
    match state.algo.as_str() {
        "sm2" => review_sm2(state, rating, today_day),
        "leitner" => review_leitner(state, rating, today_day),
        _ => review_fsrs(state, rating, today_day), // default to FSRS
    }
}

/// Compute retention estimate (0.0..=1.0) for a card, based on days since last review.
/// Uses FSRS-style forgetting curve with hardcoded decay for visualisation.
pub fn retention(state: &SrsState, today_day: i64) -> f32 {
    if state.reps == 0 {
        return 0.0;
    }
    let elapsed = (today_day - state.last_day).max(0) as f32;
    let stability = state.interval.max(0.5);
    // 0.9 ^ (elapsed / stability)
    0.9_f32.powf(elapsed / stability)
}

/// Human-readable summary of when the card is next due.
pub fn due_in(state: &SrsState, today_day: i64) -> String {
    let diff = state.due_day - today_day;
    if diff < 0 {
        format!("逾期 {} 日", -diff)
    } else if diff == 0 {
        "今日".to_string()
    } else {
        format!("{} 日後", diff)
    }
}
