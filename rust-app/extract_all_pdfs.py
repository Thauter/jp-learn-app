"""Extract all PDF data → JSON, v2 with line-collapse for ruby artefacts.

The PDFs (especially TRY! N4) render furigana as: 漢字\n假名\n假名\n漢字\n
We collapse runs of (kanji-line, kana-line, kana-line, ...) into a single line where
each kanji block is wrapped in <ruby><rb>漢字</rb><rt>假名</rt></ruby> markers.
Then we use simple line-by-line regex to extract entries.
"""
import json
import os
import re
import sys
from pypdf import PdfReader

PDF_DIR = r"C:\Users\Thoth\Documents\Jp-learn-app\pdf"
OUT_DIR = os.path.join(os.path.dirname(__file__), "public", "data")
os.makedirs(OUT_DIR, exist_ok=True)


def read_pdf_pages(filename):
    path = os.path.join(PDF_DIR, filename)
    r = PdfReader(path)
    return [p.extract_text() or "" for p in r.pages]


# ===================================================================
# Common: collapse ruby-style multi-line into single line per entry.
# After PDF extraction, a "ruby chunk" is:
#   漢字 (no spaces)
#   假名 (no spaces)
#   假名 (continuation, optional)
#   漢字 (more, no spaces)
#   假名
#   ...
# followed by a line containing the meaning (CJK characters + a few symbols).
# We join these lines by replacing internal newlines with "".
# ===================================================================
HIRA = r"[\u3040-\u309f\u30a0-\u30ff\u30fc]"
KANA_ONLY = r"[\u3040-\u309f\u30a0-\u30ff]+"
KANJI_ONLY = r"[\u4e00-\u9fff]+"


def collapse_ruby_lines(text: str) -> str:
    """Merge ruby artefact lines: alternating 漢字 / 假名 / 假名 / 漢字 / 假名 / 假名...
    Output: one line per logical entry: 漢字(假名)漢字(假名) 翻譯
    Strategy: greedy forward scan. For each line:
      - If it's a CJK-meaning line, flush buffer + emit joined line.
      - If kanji-only, add to buffer.
      - If kana-only, add to buffer.
    We KEEP accumulating kana-only lines after a kanji block until we hit a CJK-meaning
    line (which may itself be followed by sub-fragments, so flush there).
    """
    lines = text.splitlines()
    out = []
    buf = []

    def flush():
        if buf:
            out.append("".join(buf))
            buf.clear()

    for raw in lines:
        line = raw.rstrip()
        if not line:
            flush()
            continue
        # Heuristic: line contains BOTH jp-chars AND CJK meaning (Traditional Chinese)
        # i.e. line has 2+ CJK chars AND not just ruby fragments
        cjk_count = len(re.findall(r"[\u4e00-\u9fff]", line))
        kana_count = len(re.findall(r"[\u3040-\u309f\u30a0-\u30ff]", line))
        kanji_only = re.fullmatch(KANJI_ONLY, line)
        kana_only = re.fullmatch(KANA_ONLY, line)
        # 50 音 letter alone (1 hiragana + optional space + entry): just kana
        # We treat kana-only as buffer contributor
        if kanji_only:
            buf.append(line)
            continue
        if kana_only:
            buf.append(line)
            continue
        # Mixed line: if it has CJK >= 3 AND looks like a meaning-line (ends with , or 。 or chars)
        if cjk_count >= 3 and not kana_only:
            # CJK-heavy line is the meaning. Flush any kanji/kana buffer first then emit.
            if buf:
                out.append("".join(buf) + " " + line)
                buf.clear()
            else:
                out.append(line)
            continue
        # Otherwise: mixed (e.g. 'あいさつ（を）する 打招呼，問候，寒暄') — contains CJK but not 3+
        # Treat as a buffer contributor too (it may BE the full entry).
        buf.append(line)
    flush()
    return "\n".join(out)


# ===================================================================
# Extractors
# ===================================================================
def extract_vocab_n4():
    """JN027 — after collapse: lines like 'あいさつ 問候，寒暄' or '赤《あか》《ちゃん》 嬰兒，寶寶'
    + the 50音 letter line 'あ ...' or 'あ あいさつ 問候，寒暄'
    """
    pages = read_pdf_pages("JN027wordlist.pdf")
    out = []
    cur_letter = ""
    seen = set()
    for page in pages:
        collapsed = collapse_ruby_lines(page)
        for line in collapsed.splitlines():
            line = line.strip()
            if not line:
                continue
            # 50 音 letter only: 'あ' or 'あ あいさつ 問候，寒暄' (where 後面 係 entry)
            m = re.match(r"^([あ-ん])\s+(.+)$", line)
            if m and len(line) > 1 and "　" not in m.group(2):
                first = m.group(2)
                # If 'first' has Chinese characters and we can split kanji vs meaning
                mm = re.match(r"^([\u4e00-\u9fff\u3040-\u309f\u30a0-\u30ff《》\u4e00-\u9fff（）()]+?)\s{2,}(.+)$", first)
                if mm:
                    cur_letter = m.group(1)
                    kanji_block = mm.group(1)
                    meaning = mm.group(2)
                    if kanji_block not in seen:
                        seen.add(kanji_block)
                        out.append(_build_vocab_entry(kanji_block, cur_letter, meaning, "N4"))
                    continue
                # Letter-only line (1 char)
                if re.fullmatch(r"[あ-ん]", first):
                    cur_letter = first
                    continue
            # Entry line: 'kanji_kana_block + spaces + meaning'
            mm = re.match(r"^([\u4e00-\u9fff\u3040-\u309f\u30a0-\u30ff《》（）()]+?)\s{2,}(.+)$", line)
            if mm:
                kanji_block = mm.group(1)
                meaning = mm.group(2)
                if kanji_block not in seen and len(meaning) <= 60:
                    seen.add(kanji_block)
                    out.append(_build_vocab_entry(kanji_block, cur_letter, meaning, "N4"))
    return out


def _build_vocab_entry(kanji_block, cat, meaning, level):
    """Parse kanji_block which may contain 《kana》 markers after each kanji char."""
    kanji = re.sub(r"《[^》]+》", "", kanji_block)
    kana_parts = re.findall(r"《([^》]+)》", kanji_block)
    kana = "".join(kana_parts)
    # If kana empty, fall back to reading same as kanji
    if not kana:
        kana = kanji
    return {
        "kanji": kanji,
        "kana": kana,
        "romaji": "",
        "meaning": meaning.strip(),
        "example": "",
        "cat": cat,
        "level": level,
    }


def extract_grammar_n2n3():
    """170 暗誦文 — each line 'あ：...' is one example.
    No grammar labels attached. We give it the index as ID.
    """
    pages = read_pdf_pages("N2.N3參考資料N2.N3文法機能語170暗誦文.pdf")
    out = []
    seq = ["あ","い","う","え","お","か","き","く","け","こ",
           "さ","し","す","せ","そ","た","ち","つ","て","と",
           "な","に","ぬ","ね","の","は","ひ","ふ","へ","ほ",
           "ま","み","む","め","も","や","ゆ","よ","ら","り","る","れ","ろ","わ"]
    for page in pages:
        for line in page.splitlines():
            line = line.strip()
            m = re.match(r"^([あ-ろ])[：:]\s*(.+)$", line)
            if m and m.group(1) in seq:
                out.append({
                    "seq": m.group(1),
                    "example": m.group(2).strip(),
                    "level": "N2/N3",
                    "id": f"n2n3-{len(out)+1:03d}",
                })
    return out


def extract_kanji_n1():
    """N1 漢字 917字 — pattern: 'NNNN 漢字漢字漢字漢字 □例句1 □例句2 □例句3 □例句4'
    """
    pages = read_pdf_pages("N1參考資料N1漢字917字用例集.pdf")
    out = []
    seen = set()
    for page in pages:
        text = re.sub(r"　", " ", page)
        for m in re.finditer(r"(\d{4})(?:\s+\d{4}){0,3}\s+([\u4e00-\u9fff])\2\2\2\s*(.+?)(?=\d{4}(?:\s+\d{4}){0,3}\s+[\u4e00-\u9fff]|$)", text, re.S):
            kid = int(m.group(1))
            kanji = m.group(2)
            if kanji in seen or kid in seen:
                continue
            seen.add(kid); seen.add(kanji)
            body = m.group(3)
            examples = [e.strip() for e in re.split(r"[□]+", body) if e.strip()]
            cleaned = [re.sub(r"\s+", "", ex) for ex in examples[:4]]
            if cleaned:
                out.append({
                    "id": kid,
                    "kanji": kanji,
                    "level": "N1",
                    "examples": cleaned,
                })
    return out


def extract_grammar_n1_quiz():
    """N1 mock 75 頁 — '____ N 句子' + '1 A 2 B 3 C 4 D' line below."""
    pages = read_pdf_pages("N1參考資料N1文法問題集.pdf")
    out = []
    qid = 0
    for page in pages:
        lines = [l.rstrip() for l in page.splitlines()]
        i = 0
        while i < len(lines):
            line = lines[i]
            m = re.match(r"^1\s+(.+?)\s+2\s+(.+?)\s+3\s+(.+?)\s+4\s+(.+?)$", line)
            if m:
                opts = [m.group(1), m.group(2), m.group(3), m.group(4)]
                q_text = ""
                j = i - 1
                while j >= 0 and j > i - 4:
                    if "____" in lines[j] or re.search(r"\d+　", lines[j]):
                        q_text = lines[j].strip() + " " + q_text
                        break
                    j -= 1
                q_text = re.sub(r"^_+|^[　\s]+", "", q_text).strip()
                if q_text:
                    qid += 1
                    out.append({
                        "id": qid,
                        "q": q_text,
                        "options": opts,
                        "answer": 0,
                        "level": "N1",
                    })
            i += 1
    return out


def extract_vocab_n2():
    """N2 語彙整理 — format: '漢字[假名] 翻譯' or '漢字 [假名] [假名] ...翻譯'.
    Use collapse then extract first kanji block + first CJK line segment.
    """
    pages = read_pdf_pages("日語N2語彙整理-sample-密碼：mkhchu@gmail.com-已解鎖.pdf")
    out = []
    seen = set()
    for page in pages:
        collapsed = collapse_ruby_lines(page)
        for line in collapsed.splitlines():
            line = line.strip()
            if not line or "　" in line:
                continue
            if line.startswith(("【","整理","動作","複合","助詞","常用","模擬","2014","2015","2010","2012","2013","表","例","注","形容","漢字","擬聲","語彙","【2","副詞","語助","日語","From","日文","平假名")):
                continue
            if re.search(r"^(?:[あ-ん]|[ア-ン])", line) and not re.search(r"[\u4e00-\u9fff]", line):
                continue
            # Find: kanji block 1-6 chars then later a CJK meaning (5+ chars)
            # Split on first run of CJK after the kanji block
            m = re.match(r"^([\u4e00-\u9fff]{1,6})[\u3040-\u309f\u30a0-\u30ff・\s]*?(.{4,80})$", line)
            if m and any(zh in m.group(2) for zh in "的了在是不有我你他她這那會能要"):
                kanji = m.group(1)
                meaning = m.group(2)
                if kanji not in seen and len(meaning) > 3:
                    seen.add(kanji)
                    out.append({
                        "kanji": kanji,
                        "kana": "",
                        "romaji": "",
                        "meaning": meaning,
                        "example": "",
                        "cat": "N2",
                        "level": "N2",
                    })
    return out


def extract_vocab_n1():
    """N1 語彙文型分類 — find [...] bracketed compounds. Inside brackets:
    kanji / kana alternating line-by-line (e.g. 年\\nねん\\n輪\\nりん)."""
    pages = read_pdf_pages("N1參考資料N1語彙文型分類表.pdf")
    out = []
    seen = set()
    for page in pages:
        # Walk char by char; track whether we're between [ and ]
        i = 0
        text = page
        while i < len(text):
            ch = text[i]
            if ch in ("［", "["):
                # Find matching closer
                j = i + 1
                kana_buf = ""
                kanji_buf = ""
                inside = ""
                while j < len(text) and text[j] not in ("］", "]"):
                    inside += text[j]
                    j += 1
                if j >= len(text):
                    break
                # The 'inside' contains alternating kanji/kana lines. Parse by splitting on \n.
                # Pattern: 漢字A\nかなA\n漢字B\nかなB\n... (\"\\n\" separator)
                # Or: 漢字AB\nかなAB\n (compound 2-4 chars)
                # We treat: alternating lines as 漢字,かな,漢字,かな
                chunks = [c for c in inside.split("\n") if c.strip()]
                # Walk: take first chunk = kanji, second = kana, third = kanji, fourth = kana
                kanji_full = ""
                kana_full = ""
                for idx, c in enumerate(chunks):
                    if idx % 2 == 0:
                        kanji_full += c.strip()
                    else:
                        kana_full += c.strip()
                if kanji_full and len(kanji_full) >= 1 and len(kanji_full) <= 8:
                    if kanji_full not in seen:
                        seen.add(kanji_full)
                        out.append({
                            "kanji": kanji_full,
                            "kana": kana_full,
                            "romaji": "",
                            "meaning": "",
                            "example": "",
                            "cat": "N1",
                            "level": "N1",
                        })
                i = j + 1
            else:
                i += 1
    return out


def extract_grammar_n3():
    """N3 文法整理 — patterns: 'あいだ（間）' or 'あがる（上がる）' etc.
    Match: <grammar_term>（<reading>）"""
    pages = read_pdf_pages("日語N3文法整理-sample-密碼：mkhchu@gmail.com-已解鎖.pdf")
    out = []
    seen = set()
    for page in pages:
        # Search across the raw page (NOT collapsed) for these compound patterns.
        for m in re.finditer(r"([\u3040-\u309f\u4e00-\u9fff]{1,8})[（(]([\u3040-\u309f\u4e00-\u9fff]{1,12})[）)]", page):
            title = m.group(1)
            reading = m.group(2)
            # skip if reading is too long (probably meaning not reading)
            if len(reading) > 8:
                continue
            # skip if reading has no hiragana (i.e. is just kanji meaning)
            if not re.search(r"[\u3040-\u309f]", reading):
                continue
            if title in seen:
                continue
            seen.add(title)
            out.append({
                "id": len(out) + 1,
                "title": title,
                "kana": reading,
                "level": "N3",
            })
    return out


def extract_grammar_n4_extra():
    """N4 文法分類 — 動詞分類表. Lines like '00生きる・死ぬ（生死）' or '01生む・育てる'"""
    pages = read_pdf_pages("N4參考資料N4文法分類問題集.pdf")
    out = []
    seen = set()
    for page in pages:
        collapsed = collapse_ruby_lines(page)
        for line in collapsed.splitlines():
            line = line.strip()
            if not line or "　" in line or line.startswith(("提供者","電子メール","ホームページ","注：","【3","日語")):
                continue
            m = re.match(r"^(\d{2})(.+)$", line)
            if m:
                gid = int(m.group(1))
                rest = m.group(2).strip()
                if not rest or len(rest) > 40 or rest.startswith("［"):
                    continue
                # Take only first 'title-like' chunk
                title = re.split(r"[\s　]+", rest)[0]
                title_clean = re.sub(r"[《》\u3040-\u309f\u30a0-\u30ff]", "", title)
                if title_clean and title_clean not in seen and len(title_clean) >= 2:
                    seen.add(title_clean)
                    out.append({
                        "id": gid,
                        "title": title_clean,
                        "level": "N4",
                    })
    return out[:200]


def main():
    targets = [
        ("vocab_n4.json",         extract_vocab_n4),
        ("vocab_n2.json",         extract_vocab_n2),
        ("vocab_n1.json",         extract_vocab_n1),
        ("kanji_n1.json",         extract_kanji_n1),
        ("grammar_n2n3.json",     extract_grammar_n2n3),
        ("grammar_n3.json",       extract_grammar_n3),
        ("grammar_n1_quiz.json",  extract_grammar_n1_quiz),
        ("grammar_n4_extra.json", extract_grammar_n4_extra),
    ]
    for name, fn in targets:
        try:
            data = fn()
            path = os.path.join(OUT_DIR, name)
            with open(path, "w", encoding="utf-8") as f:
                json.dump(data, f, ensure_ascii=False, indent=2)
            print(f"OK   {name:30s}  {len(data):4d} entries")
        except Exception as e:
            print(f"ERR  {name}: {e}", file=sys.stderr)
            import traceback; traceback.print_exc()


if __name__ == "__main__":
    main()
