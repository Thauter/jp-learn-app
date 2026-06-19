const STORAGE_KEY = 'n4_state';

export function loadState() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? JSON.parse(raw) : defaultState();
  } catch {
    return defaultState();
  }
}

export function saveState(state) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
  } catch (e) {
    console.warn('localStorage save failed:', e);
  }
}

function defaultState() {
  return {
    done: {},
    fav: {},
    quizRight: 0,
    quizTotal: 0,
    vocab: {},
    vocabQuizRight: 0,
    vocabQuizTotal: 0
  };
}

export function esc(s) {
  return String(s)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

export function shuffle(arr) {
  const a = [...arr];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

export function rubyJP(s) {
  if (typeof s !== 'string') return esc(s);
  return s.replace(/([一-龯]+)/g, '<ruby>$1</ruby>');
}
