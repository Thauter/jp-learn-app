"""Quick PDF -> text dumper, for reviewing content before we write a proper extractor.
Usage: python extract_pdf.py <pdf_path> [pages=3]"""
import sys
from pypdf import PdfReader

if len(sys.argv) < 2:
    print("usage: python extract_pdf.py <pdf> [pages]")
    sys.exit(1)

path = sys.argv[1]
pages = int(sys.argv[2]) if len(sys.argv) > 2 else 3

r = PdfReader(path)
print(f"# {path}")
print(f"# pages: {len(r.pages)}")
print()
for i in range(min(pages, len(r.pages))):
    print(f"========== PAGE {i+1} ==========")
    text = r.pages[i].extract_text() or ""
    print(text)
    print()
