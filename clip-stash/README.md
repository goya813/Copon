# Copon

Mac 用クリップボード履歴管理アプリ。メニューバーに常駐し、コピーしたテキストの履歴を保存・検索・再利用できます。

## 機能

- クリップボードの自動監視（テキストのみ）
- 最大 500 件の履歴を SQLite で永続化
- メニューバー常駐 + グローバルショートカットで即座にアクセス
- インクリメンタル検索
- キーボードナビゲーション
- ダークモード対応
- コピー元アプリ名の表示

## 必要環境

- macOS
- [Rust](https://rustup.rs/)
- [Node.js](https://nodejs.org/)

## セットアップ

```bash
cd clip-stash
npm install
```

## 起動

```bash
# 開発モード
npm run tauri dev

# リリースビルド
npm run tauri build
```

ビルド後のアプリは `src-tauri/target/release/bundle/macos/Copon.app` に生成されます。

## 使い方

### 基本操作

1. アプリを起動するとメニューバーにアイコンが表示されます
2. テキストをコピーすると自動的に履歴に保存されます
3. メニューバーアイコンをクリック、または `Cmd+Shift+V` で履歴パネルを開きます
4. 履歴のアイテムをクリックすると、その内容がペーストされます

### キーボードショートカット

| キー | 操作 |
|------|------|
| `Cmd+Shift+V` | 履歴パネルの表示/非表示（グローバル） |
| `↑` / `↓` / `Ctrl+P` / `Ctrl+N` | アイテムの選択移動 |
| `Ctrl+A` | 先頭のアイテムに移動 |
| `Ctrl+E` | 末尾のアイテムに移動 |
| `Enter` | 選択中のアイテムをペースト |
| `Escape` | パネルを閉じる |
| `Cmd+K` / `/` | 検索バーにフォーカス |
| `Backspace` / `Delete` | 選択中のアイテムを削除 |

### メニューバー

- **左クリック**: 履歴パネルの表示/非表示
- **右クリック**: コンテキストメニュー（履歴をクリア / 終了）

### データの保存場所

履歴は `~/Library/Application Support/copon/history.db` に保存されます。アプリを再起動しても履歴は保持されます。

## 技術スタック

- [Tauri v2](https://v2.tauri.app/) - アプリケーションフレームワーク
- [Rust](https://www.rust-lang.org/) - バックエンド
- Vanilla JS/HTML/CSS - フロントエンド
- [SQLite](https://www.sqlite.org/) (rusqlite) - データ永続化
- [arboard](https://github.com/1Password/arboard) - クリップボードアクセス
