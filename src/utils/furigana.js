export function init() {
  const hidden = localStorage.getItem('n4_hide_furigana') === '1';
  document.documentElement.classList.toggle('hide-furigana', hidden);
  const btn = document.getElementById('furiganaBtn');
  if (btn) btn.textContent = hidden ? '顯示50音' : '隱藏50音';
}

export function toggle() {
  const hidden = document.documentElement.classList.toggle('hide-furigana');
  localStorage.setItem('n4_hide_furigana', hidden ? '1' : '0');
  const btn = document.getElementById('furiganaBtn');
  if (btn) btn.textContent = hidden ? '顯示50音' : '隱藏50音';
}
