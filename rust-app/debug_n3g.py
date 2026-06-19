import sys, re
sys.path.insert(0, r"C:\Users\Thoth\Documents\Jp-learn-app\rust-app")
from extract_all_pdfs import read_pdf_pages
pages = read_pdf_pages("日語N3文法整理-sample-密碼：mkhchu@gmail.com-已解鎖.pdf")
text = "\n".join(pages)
matches = re.findall(r"([\u3040-\u309f\u4e00-\u9fff]{1,8})[（(]([\u3040-\u309f\u4e00-\u9fff]{1,12})[）)]", text)
print(f"matches: {len(matches)}")
# Apply filters
filtered = []
for t, r in matches:
    if len(r) > 8: continue
    if not re.search(r"[\u3040-\u309f]", r): continue
    filtered.append((t, r))
print(f"after filter: {len(filtered)}")
for t, r in filtered:
    print(f"  {t} ({r})")
