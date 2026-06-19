"""Debug vocab_n1"""
import sys
sys.path.insert(0, r"C:\Users\Thoth\Documents\Jp-learn-app\rust-app")
from extract_all_pdfs import read_pdf_pages
pages = read_pdf_pages("N1參考資料N1語彙文型分類表.pdf")
text = pages[0]
print("=== FIRST 2000 ===")
print(text[:2000])
print("=== END ===")
import re
matches = list(re.finditer(r"([\u3040-\u309f\u30a0-\u30ff]+)［", text))
print(f"matches with ［ after kana: {len(matches)}")
