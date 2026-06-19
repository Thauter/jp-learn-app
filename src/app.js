import { GRAMMAR, BASICS, COMPARISONS, VOCAB, QUESTIONS, FURI } from './data/index.js';
import { shuffle, esc, rubyJP, saveState, loadState } from './utils/helpers.js';
import { init as initFurigana, toggle as toggleFurigana } from './utils/furigana.js';

const $ = s => document.querySelector(s);
const $$ = s => [...document.querySelectorAll(s)];

export class App {
  constructor() {
    this.state = loadState();
    this.currentCat = '全部';
    this.onlyFav = false;
    this.flashIndex = 0;
    this.flashOpen = false;
    this.qIndex = 0;
    this.qAnswered = false;
    this.currentDaily = [];
    this.dailyReveal = {};
    this.vocabQ = null;
    this.vocabQAnswered = false;
  }

  init() {
    this.renderSidebar();
    this.renderTopbar();
    this.renderHome();
    this.renderBasics();
    this.renderGrammar();
    this.renderCompare();
    this.renderFlashcards();
    this.renderQuiz();
    this.renderVocab();
    this.renderPlan();
    this.updateStats();
    this.initFurigana();
    this.handleNavigation();
    initFurigana();
  }

  // ─── Navigation ──────────────────────────────────────────────────────────

  handleNavigation() {
    window.addEventListener('hashchange', () => this.navigate());
    this.navigate();
  }

  navigate() {
    const hash = location.hash.slice(1) || 'home';
    $$('section').forEach(s => s.classList.toggle('hidden', s.id !== hash));
    $$('.nav a').forEach(a => {
      const href = a.getAttribute('href');
      a.style.fontWeight = href === `#${hash}` ? 'bold' : '';
    });
  }

  // ─── Render Methods ────────────────────────────────────────────────────────

  renderSidebar() {
    const cats = ['全部', ...new Set(GRAMMAR.map(g => g.cat))];
    const aside = document.createElement('aside');
    aside.id = 'side';
    aside.innerHTML = `
      <div class="brand">
        <div class="logo">N4</div>
        <div><b>JLPT N4 互動大全</b><div class="muted">Grammar Web App</div></div>
      </div>
      <input id="sideSearch" class="search" placeholder="搵文法 / 例句 / 意思..." oninput="app.onSearch()">
      <div class="nav">
        <div class="nav-section">Study</div>
        <a href="#home">首頁 Dashboard</a>
        <a href="#basics">基礎變化表</a>
        <a href="#grammar">N4 文法卡</a>
        <a href="#compare">混淆比較</a>
        <a href="#flashcards">Flashcards</a>
        <a href="#quiz">練習題</a>
        <a href="#vocab">單字小表</a>
        <a href="#plan">30日溫習計劃</a>
        <div class="nav-section">Tools</div>
        <a onclick="app.resetProgress()">清除進度</a>
        <a onclick="window.print()">列印 / 另存 PDF</a>
      </div>
    `;
    $('#app').appendChild(aside);
  }

  renderTopbar() {
    const topbar = document.createElement('div');
    topbar.className = 'topbar';
    topbar.innerHTML = `
      <button class="mobile-menu" onclick="document.querySelector('aside').classList.toggle('open')">☰ Menu</button>
      <input id="search" class="search" placeholder="Search：例 〜ようになる / 因為 / て形" oninput="app.onSearch()">
      <button id="furiganaBtn" onclick="app.toggleFurigana()">隱藏50音</button>
      <button onclick="app.toggleTheme()">🌗</button>
    `;
    $('#app').appendChild(topbar);
  }

  renderHome() {
    const section = document.createElement('section');
    section.id = 'home';
    section.innerHTML = `
      <div class="hero">
        <div class="hero-grid">
          <div>
            <p class="muted">由零開始讀到考試 · Interactive HTML/CSS/JS</p>
            <h1>JLPT N4 文法大全<br>互動溫書網頁</h1>
            <p>呢版係可以真係用嚟溫：文法卡可搜尋、可收藏、可標記完成；Flashcard 可以抽問；Quiz 有 ABCD 洗牌、即時答案同錯題提示。打開 HTML 就用到，唔洗 server。</p>
            <div class="actions">
              <a class="btn primary" href="#grammar">開始溫文法</a>
              <a class="btn" href="#quiz">做練習題</a>
              <button onclick="app.exportProgress()">匯出進度</button>
            </div>
          </div>
          <div class="card">
            <h3>今日打法</h3>
            <p>1. 先睇 <span class="kbd">基礎變化</span></p>
            <p>2. 每日清 10 張文法卡 + 12 個單字</p>
            <p>3. 做 20 題 Quiz</p>
            <p>4. 錯題即刻收藏，考前返炒</p>
          </div>
        </div>
        <div class="stats">
          <div class="stat"><b id="totalCount">0</b><span>文法項目</span></div>
          <div class="stat"><b id="doneCount">0</b><span>已完成</span></div>
          <div class="stat"><b id="favCount">0</b><span>收藏</span></div>
          <div class="stat"><b id="quizScore">0%</b><span>Quiz 正確率</span></div>
        </div>
      </div>
    `;
    $('#app').appendChild(section);
  }

  renderBasics() {
    const section = document.createElement('section');
    section.id = 'basics';
    section.innerHTML = `
      <h2>Part 1｜基礎變化表</h2>
      <div class="section-note">N4 唔係背句型名就得，最麻煩係接續。て形、ない形、た形唔熟，後面會一路甩轆。</div>
      <div id="basicTables"></div>
    `;
    $('#app').appendChild(section);
    $('#basicTables').innerHTML = BASICS.map(b => `
      <div class="card">
        <h3 class="jp">${rubyJP(b.title)}</h3>
        <table>
          <tr>
            <th>${rubyJP('原形')}</th>
            <th>ます形 / ${rubyJP('過去')}</th>
            <th>て形 / ${rubyJP('否定')}</th>
            <th>た形 / ${rubyJP('連接')}</th>
            <th>ない形 / ${rubyJP('補充')}</th>
          </tr>
          ${b.rows.map(r => `<tr>${r.map(c => `<td class="jp">${rubyJP(c)}</td>`).join('')}</tr>`).join('')}
        </table>
      </div>
    `).join('');
  }

  renderGrammar() {
    const section = document.createElement('section');
    section.id = 'grammar';
    section.innerHTML = `
      <h2>Part 2｜N4 文法卡</h2>
      <div class="filters" id="filters"></div>
      <div id="grammarGrid" class="grid"></div>
    `;
    $('#app').appendChild(section);
    this.renderFilters();
    this.doRenderGrammar();
  }

  renderFilters() {
    const cats = ['全部', ...new Set(GRAMMAR.map(g => g.cat))];
    $('#filters').innerHTML = cats.map(c => `
      <span class="chip ${c === this.currentCat ? 'active' : ''}" onclick="app.setCat('${esc(c)}')">${esc(c)}</span>
    `).join('');
  }

  doRenderGrammar() {
    const s = this.getSearchText();
    const arr = GRAMMAR.filter(g =>
      (this.currentCat === '全部' || g.cat === this.currentCat) &&
      (!this.onlyFav || this.state.fav[g.id]) &&
      (!s || [g.title, g.kana, g.romaji, g.meaning, g.connect, g.example, g.translation, g.trap, g.cat].join(' ').toLowerCase().includes(s))
    );

    $('#grammarGrid').innerHTML = arr.map(g => `
      <article class="card">
        <div class="grammar-title">
          <div>
            <span class="tag">${esc(g.cat)}</span>
            <h3 class="jp">${g.id}. ${rubyJP(g.title)}</h3>
            <div class="reading jp">${esc(g.kana || '')}</div>
            <div class="reading romaji">${esc(g.romaji || '')}</div>
          </div>
          <button class="star ${this.state.fav[g.id] ? 'on' : ''}" onclick="app.toggleFav(${g.id})" aria-label="收藏">★</button>
        </div>
        <p><b>意思：</b>${esc(g.meaning)}</p>
        <div class="formula jp">接續：${rubyJP(g.connect)}</div>
        <div class="example">
          <p class="jp">${rubyJP(g.example)}</p>
          <p class="muted">${esc(g.translation)}</p>
        </div>
        <p><b>考試伏位：</b>${esc(g.trap)}</p>
        <div class="actions">
          <button class="done ${this.state.done[g.id] ? 'on' : ''}" onclick="app.toggleDone(${g.id})">
            ${this.state.done[g.id] ? '✓ 已完成' : '未完成'}
          </button>
          <button onclick="app.speakJP('${esc(g.title)}')">🔊 朗讀</button>
          <button onclick="app.showInCompare('${esc(g.title)}')">比較</button>
        </div>
      </article>
    `).join('');
  }

  renderCompare() {
    const section = document.createElement('section');
    section.id = 'compare';
    section.innerHTML = `
      <h2>Part 3｜常見混淆比較</h2>
      <div id="compareBox" class="grid"></div>
    `;
    $('#app').appendChild(section);
    $('#compareBox').innerHTML = COMPARISONS.map(c => `
      <div class="card">
        <h3 class="jp">${rubyJP(c[0])} vs ${rubyJP(c[1])}</h3>
        <p>${esc(c[2])}</p>
      </div>
    `).join('');
  }

  renderFlashcards() {
    const section = document.createElement('section');
    section.id = 'flashcards';
    section.innerHTML = `
      <h2>Part 4｜Flashcards</h2>
      <div class="card flash" id="flash" onclick="app.flipFlash()" tabindex="0" role="button" aria-label="點擊反轉">
        <div>
          <p class="muted">㩒卡反轉</p>
          <div class="big jp" id="flashFront">〜と思う</div>
          <p id="flashBack" class="hidden"></p>
        </div>
      </div>
      <div class="actions" style="justify-content:center">
        <button onclick="app.prevFlash()">上一張</button>
        <button onclick="app.randomFlash()">隨機抽</button>
        <button onclick="app.nextFlash()">下一張</button>
      </div>
    `;
    $('#app').appendChild(section);
    this.renderFlash();
  }

  renderQuiz() {
    const section = document.createElement('section');
    section.id = 'quiz';
    section.innerHTML = `
      <h2>Part 5｜N4 練習題</h2>
      <div class="card quiz">
        <p class="muted" id="quizMeta"></p>
        <h3 id="questionText"></h3>
        <div id="options"></div>
        <p id="answerNote"></p>
        <div class="actions">
          <button onclick="app.nextQuestion()">下一題</button>
          <button onclick="app.restartQuiz()">重新開始</button>
        </div>
      </div>
    `;
    $('#app').appendChild(section);
    this.renderQuestion();
  }

  renderVocab() {
    const section = document.createElement('section');
    section.id = 'vocab';
    const cats = ['全部', ...new Set(VOCAB.map(v => v[0]))];
    section.innerHTML = `
      <h2>Part 6｜N4 單字訓練場</h2>
      <div class="section-note">新版唔再叫你由第一行背到最尾。系統會優先抽「未學＋到期要重溫」嘅字，再用主動回想、間隔重溫同即時 Quiz，實際好多。</div>

      <div class="vocab-stats">
        <div class="stat"><b id="vocabTotalStat">0</b><span>單字總數</span></div>
        <div class="stat"><b id="vocabNewStat">0</b><span>未開始</span></div>
        <div class="stat"><b id="vocabLearningStat">0</b><span>學習中／到期</span></div>
        <div class="stat"><b id="vocabMasterStat">0</b><span>已熟習</span></div>
      </div>

      <div class="study-method">
        <div class="card">
          <h3>每輪 20 分鐘</h3>
          <p><b>5 分鐘：</b>遮住答案，先讀漢字同 kana。</p>
          <p><b>8 分鐘：</b>每個字自己講意思，再開答案。</p>
          <p><b>5 分鐘：</b>做 Quick Quiz，錯字按「唔記得」。</p>
          <p><b>2 分鐘：</b>揀 3 個字自己作句，真係輸出一次。</p>
        </div>
        <div class="card">
          <h3>有效學法</h3>
          <p>✅ 先估答案，再睇答案。</p>
          <p>✅ 同一個字隔日、3日、7日再見。</p>
          <p>✅ 漢字＋kana＋例句一齊記。</p>
          <p>❌ 唔好淨睇 romaji；會搞到 kana 永遠讀唔順。</p>
        </div>
      </div>

      <div class="card vocab-card">
        <div class="study-head">
          <div>
            <h3>今日溫習組 <span id="dailyBatchMeta" class="muted"></span></h3>
            <p class="muted">先自己讀同估意思，之後先㩒「顯示答案」。</p>
          </div>
          <div class="actions">
            <button onclick="app.randomDailyWords()">換一批</button>
            <button onclick="app.reviewDueWords()">只溫到期字</button>
          </div>
        </div>
        <div id="dailyWords" class="daily-word-grid"></div>
      </div>

      <div class="card vocab-quiz">
        <div class="study-head">
          <div>
            <h3>單字 Quick Quiz</h3>
            <p id="vocabQuizMeta" class="muted"></p>
          </div>
          <button onclick="app.nextVocabQuiz()">換題</button>
        </div>
        <div id="vocabQuizQuestion" class="vocab-quiz-question"></div>
        <div id="vocabQuizOptions"></div>
        <p id="vocabQuizNote"></p>
      </div>

      <h3 style="margin-top:28px">完整單字庫</h3>
      <div class="vocab-tools">
        <input id="vocabSearch" class="search" placeholder="搜尋：予約 / よやく / yoyaku / 預約" oninput="app.renderVocabList()">
        <select id="vocabCat" class="search" onchange="app.renderVocabList()">
          ${cats.map(c => `<option>${esc(c)}</option>`).join('')}
        </select>
        <select id="vocabStatus" class="search" onchange="app.renderVocabList()">
          <option value="全部">全部狀態</option>
          <option value="new">未開始</option>
          <option value="learning">學習中</option>
          <option value="mastered">已熟習</option>
          <option value="due">到期重溫</option>
        </select>
      </div>
      <p class="muted" id="vocabCount"></p>
      <div class="table-wrap">
        <table id="vocabTable">
          <thead>
            <tr>
              <th>類別</th><th>漢字</th><th>假名</th><th>Romaji</th><th>意思</th><th>状態</th><th>操作</th>
            </tr>
          </thead>
          <tbody id="vocabTbody"></tbody>
        </table>
      </div>
    `;
    $('#app').appendChild(section);
    this.renderVocabStats();
    this.randomDailyWords();
    this.nextVocabQuiz();
    this.renderVocabList();
  }

  renderPlan() {
    const section = document.createElement('section');
    section.id = 'plan';
    section.innerHTML = `
      <h2>Part 7｜30日溫習計劃</h2>
      <div id="planGrid" class="mini-grid"></div>
    `;
    $('#app').appendChild(section);
    const html = [];
    for (let d = 1; d <= 30; d++) {
      const start = (d - 1) * 4 + 1;
      const end = Math.min(d * 4, GRAMMAR.length);
      const focus = d % 7 === 0
        ? '本週總重溫＋40題混合 Quiz'
        : `文法 ${start}–${end}＋新字 12 個＋到期字重溫`;
      html.push(`
        <div class="card">
          <h3>Day ${d}</h3>
          <p>${focus}</p>
          <p class="muted">先回想 → 開答案 → 讀例句 → 自己作一句 → Quiz</p>
        </div>
      `);
    }
    $('#planGrid').innerHTML = html.join('');
  }

  // ─── Vocab Logic ───────────────────────────────────────────────────────────

  renderVocabStats() {
    let counts = { new: 0, learning: 0, mastered: 0, due: 0 };
    VOCAB.forEach(v => {
      const s = this.vocabStatus(v);
      counts[s === 'due' ? 'due' : s]++;
    });
    $('#vocabTotalStat').textContent = VOCAB.length;
    $('#vocabNewStat').textContent = counts.new;
    $('#vocabLearningStat').textContent = counts.learning + counts.due;
    $('#vocabMasterStat').textContent = counts.mastered;
  }

  vocabKey(v) { return v[1] + '|' + v[2]; }

  vocabRec(v) {
    const k = this.vocabKey(v);
    return this.state.vocab[k] || { level: 0, wrong: 0, next: 0, last: 0 };
  }

  vocabStatus(v) {
    const r = this.vocabRec(v);
    const now = Date.now();
    if (r.level >= 4) return r.next <= now ? 'due' : 'mastered';
    if (r.level > 0) return r.next <= now ? 'due' : 'learning';
    return 'new';
  }

  statusLabel(s) {
    return { new: '未開始', learning: '學習中', mastered: '已熟習', due: '到期重溫' }[s] || s;
  }

  saveVocabResult(i, result) {
    const v = VOCAB[i];
    const k = this.vocabKey(v);
    const r = this.vocabRec(v);
    const now = Date.now();
    const day = 86400000;

    if (result === 'again') {
      r.level = 0;
      r.wrong++;
      r.next = now + day;
    } else if (result === 'hard') {
      r.level = Math.max(0, r.level - 1);
      r.next = now + day * Math.min(r.level + 1, 7);
    } else if (result === 'good') {
      r.level++;
      r.next = now + day * Math.min(r.level + 1, 30);
    } else if (result === 'easy') {
      r.level += 2;
      r.next = now + day * Math.min(r.level + 1, 60);
    }
    r.last = now;
    this.state.vocab[k] = r;
    saveState(this.state);
    this.renderVocabStats();
  }

  renderVocabList() {
    const q = ($('#vocabSearch')?.value || '').trim().toLowerCase();
    const cat = $('#vocabCat')?.value || '全部';
    const st = $('#vocabStatus')?.value || '全部';

    const arr = VOCAB.map((v, i) => ({ v, i })).filter(x =>
      (cat === '全部' || x.v[0] === cat) &&
      (st === '全部' || this.vocabStatus(x.v) === st) &&
      (!q || x.v.join(' ').toLowerCase().includes(q))
    );

    $('#vocabCount').textContent = `顯示 ${arr.length} / ${VOCAB.length} 個單字`;
    $('#vocabTbody').innerHTML = arr.map(({ v, i }) => {
      const s = this.vocabStatus(v);
      return `
        <tr>
          <td>${esc(v[0])}</td>
          <td class="jp">${esc(v[1])}</td>
          <td class="jp">${esc(v[2])}</td>
          <td class="romaji">${esc(v[3])}</td>
          <td>${esc(v[4])}</td>
          <td><span class="status-badge status-${s}">${this.statusLabel(s)}</span></td>
          <td class="small-actions">
            <button onclick="app.speakJP('${esc(v[2])}')">🔊</button>
          </td>
        </tr>
      `;
    }).join('');
  }

  pickStudyWords(onlyDue = false) {
    const due = [], fresh = [], other = [];
    VOCAB.forEach((v, i) => {
      const s = this.vocabStatus(v);
      if (s === 'due') due.push(i);
      else if (s === 'new') fresh.push(i);
      else other.push(i);
    });
    const pool = onlyDue
      ? shuffle([...due])
      : [...shuffle([...due]), ...shuffle([...fresh]), ...shuffle([...other])];
    const old = new Set(this.currentDaily);
    return pool.filter(i => !old.has(i)).slice(0, 12);
  }

  randomDailyWords() {
    this.currentDaily = this.pickStudyWords(false);
    this.dailyReveal = {};
    this.renderDailyWords();
  }

  reviewDueWords() {
    this.currentDaily = this.pickStudyWords(true);
    this.dailyReveal = {};
    this.renderDailyWords();
  }

  renderDailyWords() {
    const html = this.currentDaily.map(i => {
      const v = VOCAB[i];
      const show = !!this.dailyReveal[i];
      return `
        <div class="daily-word-card">
          <div class="word jp">${esc(v[1])}</div>
          <div class="reading">${esc(v[2])} · ${esc(v[3])}</div>
          <div class="answer-box ${show ? '' : 'hidden'}" id="dw-${i}">
            <div>${esc(v[4])}</div>
            <p class="muted jp" style="font-size:13px">${esc(v[5])}</p>
          </div>
          <button class="btn" style="margin-top:8px" onclick="app.toggleDailyAnswer(${i})">
            ${show ? '隱藏答案' : '顯示答案'}
          </button>
        </div>
      `;
    }).join('');
    $('#dailyWords').innerHTML = html || '<p class="muted">暫無需要溫習既單字</p>';
    $('#dailyBatchMeta').textContent = this.currentDaily.length ? `（${this.currentDaily.length} 個字）` : '';
  }

  toggleDailyAnswer(i) {
    this.dailyReveal[i] = !this.dailyReveal[i];
    this.renderDailyWords();
  }

  buildVocabQuiz() {
    const targetIndex = Math.floor(Math.random() * VOCAB.length);
    const target = VOCAB[targetIndex];
    const choices = [target[4]];
    const pool = shuffle(VOCAB.filter((v, i) => i !== targetIndex && v[4] !== target[4]).map(v => v[4]));
    choices.push(...pool.slice(0, 3));
    const answer = 0;
    this.vocabQ = { targetIndex, answer, choices: shuffle(choices) };
    this.vocabQAnswered = false;
  }

  renderVocabQuiz() {
    if (!this.vocabQ) return;
    const v = VOCAB[this.vocabQ.targetIndex];
    $('#vocabQuizQuestion').innerHTML = `<span class="jp">${esc(v[1])}</span> 係咩意思？`;
    $('#vocabQuizMeta').textContent = `正確：${this.state.vocabQuizRight} | 總數：${this.state.vocabQuizTotal}`;
    $('#vocabQuizOptions').innerHTML = this.vocabQ.choices.map((c, i) => `
      <button class="option" onclick="app.answerVocabQuiz(${i})">${esc(c)}</button>
    `).join('');
    $('#vocabQuizNote').textContent = '';
  }

  answerVocabQuiz(i) {
    if (this.vocabQAnswered) return;
    this.vocabQAnswered = true;
    const ok = i === this.vocabQ.answer;
    this.state.vocabQuizTotal++;
    if (ok) this.state.vocabQuizRight++;

    const v = VOCAB[this.vocabQ.targetIndex];
    const k = this.vocabKey(v);
    const r = this.vocabRec(v);
    const day = 86400000;

    if (ok) {
      r.level = Math.min(r.level + 1, 4);
      r.next = Date.now() + day * (r.level + 1);
    } else {
      r.level = 0;
      r.wrong++;
      r.next = Date.now() + day;
    }
    r.last = Date.now();
    this.state.vocab[k] = r;
    saveState(this.state);

    const opts = $$('.option');
    opts.forEach((el, idx) => {
      el.disabled = true;
      if (idx === this.vocabQ.answer) el.classList.add('correct');
      if (idx === i && idx !== this.vocabQ.answer) el.classList.add('wrong');
    });
    $('#vocabQuizNote').innerHTML = `
      <b>例句：</b><span class="jp">${esc(v[5])}</span><br>
      <b>状態：</b>${ok ? '✅ 記得曬！' : '❌ 再睇多次'}
    `;
    this.renderVocabStats();
  }

  nextVocabQuiz() {
    this.buildVocabQuiz();
    this.renderVocabQuiz();
  }

  // ─── Flashcard Logic ───────────────────────────────────────────────────────

  renderFlash() {
    const g = GRAMMAR[this.flashIndex % GRAMMAR.length];
    if (!g) return;
    this.flashOpen = false;
    $('#flashFront').innerHTML = rubyJP(g.title);
    $('#flashBack').classList.add('hidden');
    $('#flashBack').innerHTML = `
      意思：${esc(g.meaning)}<br>
      接續：<span class="jp">${rubyJP(g.connect)}</span><br>
      <span class="jp">${rubyJP(g.example)}</span><br>${esc(g.translation)}
    `;
  }

  flipFlash() {
    this.flashOpen = !this.flashOpen;
    $('#flashBack').classList.toggle('hidden', !this.flashOpen);
  }

  nextFlash() {
    this.flashIndex = (this.flashIndex + 1) % GRAMMAR.length;
    this.renderFlash();
  }

  prevFlash() {
    this.flashIndex = (this.flashIndex - 1 + GRAMMAR.length) % GRAMMAR.length;
    this.renderFlash();
  }

  randomFlash() {
    this.flashIndex = Math.floor(Math.random() * GRAMMAR.length);
    this.renderFlash();
  }

  // ─── Quiz Logic ────────────────────────────────────────────────────────────

  renderQuestion() {
    this.qAnswered = false;
    const q = QUESTIONS[this.qIndex % QUESTIONS.length];
    const shuffledOptions = shuffle(q.options.map((o, i) => ({ o, i })));
    this.shuffledAnswers = shuffledOptions;

    $('#quizMeta').innerHTML = `第 ${this.qIndex + 1} 題 / ${QUESTIONS.length}｜<span class="jp">${rubyJP(q.grammar)}</span>`;
    $('#questionText').innerHTML = `<span class="jp">${rubyJP(q.q)}</span>`;
    $('#answerNote').textContent = '';
    $('#options').innerHTML = shuffledOptions.map(({ o, i }) => `
      <button class="option" onclick="app.answer(${i})">${String.fromCharCode(65 + i)}. ${esc(o)}</button>
    `).join('');
  }

  answer(i) {
    if (this.qAnswered) return;
    this.qAnswered = true;
    const q = QUESTIONS[this.qIndex % QUESTIONS.length];
    this.state.quizTotal++;
    if (i === 0) this.state.quizRight++;
    saveState(this.state);

    $$('.option').forEach((el, idx) => {
      el.disabled = true;
      if (idx === 0) el.classList.add('correct');
      if (idx === i && idx !== 0) el.classList.add('wrong');
    });
    $('#answerNote').innerHTML = `<b>解釋：</b>${esc(q.note)}`;
    this.updateStats();
  }

  nextQuestion() {
    this.qIndex = (this.qIndex + 1) % QUESTIONS.length;
    this.renderQuestion();
  }

  restartQuiz() {
    this.qIndex = 0;
    this.state.quizRight = 0;
    this.state.quizTotal = 0;
    saveState(this.state);
    this.renderQuestion();
    this.updateStats();
  }

  // ─── Stats ─────────────────────────────────────────────────────────────────

  updateStats() {
    $('#totalCount').textContent = GRAMMAR.length;
    $('#doneCount').textContent = Object.keys(this.state.done || {}).length;
    $('#favCount').textContent = Object.keys(this.state.fav || {}).length;
    const pct = this.state.quizTotal ? Math.round(this.state.quizRight / this.state.quizTotal * 100) : 0;
    $('#quizScore').textContent = pct + '%';
  }

  // ─── Actions ────────────────────────────────────────────────────────────────

  onSearch() {
    this.doRenderGrammar();
  }

  setCat(c) {
    this.currentCat = c;
    this.onlyFav = false;
    this.renderFilters();
    this.doRenderGrammar();
  }

  toggleFav(id) {
    if (this.state.fav[id]) delete this.state.fav[id];
    else this.state.fav[id] = 1;
    saveState(this.state);
    this.doRenderGrammar();
    this.updateStats();
  }

  toggleDone(id) {
    if (this.state.done[id]) delete this.state.done[id];
    else this.state.done[id] = 1;
    saveState(this.state);
    this.doRenderGrammar();
    this.updateStats();
  }

  getSearchText() {
    return (($('#search')?.value || '') + ' ' + ($('#sideSearch')?.value || '')).trim().toLowerCase();
  }

  toggleFurigana() {
    toggleFurigana();
  }

  toggleTheme() {
    const dark = document.documentElement.dataset.theme === 'dark';
    document.documentElement.dataset.theme = dark ? '' : 'dark';
    localStorage.setItem('n4_theme', dark ? '' : 'dark');
  }

  resetProgress() {
    if (!confirm('真係清除所有完成/收藏/quiz進度？')) return;
    this.state = { done: {}, fav: {}, quizRight: 0, quizTotal: 0, vocab: {}, vocabQuizRight: 0, vocabQuizTotal: 0 };
    saveState(this.state);
    this.doRenderGrammar();
    this.renderVocabStats();
    this.randomDailyWords();
    this.renderVocabList();
    this.nextVocabQuiz();
    this.updateStats();
  }

  exportProgress() {
    const blob = new Blob([JSON.stringify(this.state, null, 2)], { type: 'application/json' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = 'jlpt_n4_progress.json';
    a.click();
  }

  speakJP(text) {
    try {
      speechSynthesis.cancel();
      const u = new SpeechSynthesisUtterance(text);
      u.lang = 'ja-JP';
      speechSynthesis.speak(u);
    } catch (e) {
      alert('呢個 browser 唔支援朗讀。');
    }
  }

  showInCompare(title) {
    location.hash = 'compare';
    this.navigate();
  }
}

window.app = new App();
