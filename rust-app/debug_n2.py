"""Debug vocab_n2"""
import sys
sys.path.insert(0, r"C:\Users\Thoth\Documents\Jp-learn-app\rust-app")
from extract_all_pdfs import read_pdf_pages, collapse_ruby_lines
pages = read_pdf_pages("日語N2語彙整理-sample-密碼：mkhchu@gmail.com-已解鎖.pdf")
collapsed = collapse_ruby_lines(pages[0])
for line in collapsed.splitlines()[:30]:
    print(repr(line))
