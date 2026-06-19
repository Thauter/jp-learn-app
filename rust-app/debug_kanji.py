import re
text = "0001 0001 0001 0001 亜亜亜亜 □丘\n"
# Approach: match 4-digit number, optionally repeated, then 漢字×4
m = re.search(r"(\d{4})(?:\s+\1){0,3}\s+([\u4e00-\u9fff])\2\2\2", text)
print("simple:", m)
# Try without back-ref
m2 = re.search(r"(\d{4})(?:\s+\d{4}){0,3}\s+([\u4e00-\u9fff])\2\2\2", text)
print("digits:", m2)
# Even simpler
m3 = re.search(r"\b(\d{4})\b.*?([\u4e00-\u9fff])\2\2\2", text)
print("lazy:", m3)
