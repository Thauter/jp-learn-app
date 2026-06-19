# JLPT N4 互動文法大全

一個純 client-side 嘅 JLPT N4 日語文法溫習工具，無需 server，直接喺瀏覽器運行。

## 功能

- 📚 131 個 N4 文法點
- 🎴 Flashcard 系統
- 📝 Quiz 練習（選項洗牌）
- 📖 單字訓練場（間隔重複演算法）
- 🌙 Dark Mode
- 💾 進度自動儲存（localStorage）
- 📱 支援 mobile

## 開發

```bash
npm install
npm run dev    # 開發伺服器
npm run build  # 構建 production 版本
```

## 部署

推送至 `main` 分支會自動部署至 GitHub Pages。

## 技術棧

- Vanilla JavaScript (ES Modules)
- Vite (Build tool)
- CSS Custom Properties
- Web Speech API (日語朗讀)
- localStorage (進度儲存)
