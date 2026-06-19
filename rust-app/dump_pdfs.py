"""Dump all PDF pages to txt files for inspection.
Usage: python dump_pdfs.py
Output: rust-app/_pdfdump/<name>.txt
"""
import os
import sys
from pypdf import PdfReader

PDFS = [
    ("vocab_n4",        r"C:\Users\Thoth\Documents\Jp-learn-app\pdf\JN027wordlist.pdf"),
    ("vocab_n2",        r"C:\Users\Thoth\Documents\Jp-learn-app\pdf\日語N2語彙整理-sample-密碼：mkhchu@gmail.com-已解鎖.pdf"),
    ("vocab_n1",        r"C:\Users\Thoth\Documents\Jp-learn-app\pdf\N1參考資料N1語彙文型分類表.pdf"),
    ("kanji_n1",        r"C:\Users\Thoth\Documents\Jp-learn-app\pdf\N1參考資料N1漢字917字用例集.pdf"),
    ("grammar_n2n3",    r"C:\Users\Thoth\Documents\Jp-learn-app\pdf\N2.N3參考資料N2.N3文法機能語170暗誦文.pdf"),
    ("grammar_n3",      r"C:\Users\Thoth\Documents\Jp-learn-app\pdf\日語N3文法整理-sample-密碼：mkhchu@gmail.com-已解鎖.pdf"),
    ("grammar_n1_quiz", r"C:\Users\Thoth\Documents\Jp-learn-app\pdf\N1參考資料N1文法問題集.pdf"),
    ("grammar_n4_extra",r"C:\Users\Thoth\Documents\Jp-learn-app\pdf\N4參考資料N4文法分類問題集.pdf"),
]

OUT = os.path.join(os.path.dirname(__file__), "_pdfdump")
os.makedirs(OUT, exist_ok=True)

for name, path in PDFS:
    if not os.path.isfile(path):
        print(f"SKIP {name} (missing)")
        continue
    try:
        r = PdfReader(path)
    except Exception as e:
        print(f"ERR  {name}: {e}")
        continue
    out_path = os.path.join(OUT, name + ".txt")
    with open(out_path, "w", encoding="utf-8") as f:
        f.write(f"# {name}\n# {path}\n# pages={len(r.pages)}\n\n")
        for i, p in enumerate(r.pages):
            f.write(f"========== PAGE {i+1} ==========\n")
            text = p.extract_text() or ""
            f.write(text)
            f.write("\n\n")
    print(f"OK   {name} -> {out_path}  ({len(r.pages)}p)")
