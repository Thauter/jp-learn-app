"""Debug vocab_n4 collapse."""
import sys
sys.path.insert(0, r"C:\Users\Thoth\Documents\Jp-learn-app\rust-app")
from extract_all_pdfs import read_pdf_pages, collapse_ruby_lines
pages = read_pdf_pages("JN027wordlist.pdf")
text = pages[0]
collapsed = collapse_ruby_lines(text)
for line in collapsed.splitlines()[:40]:
    print(repr(line))
