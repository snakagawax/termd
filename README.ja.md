日本語 | [English](README.md)

# termd

[![CI](https://github.com/snakagawax/termd/actions/workflows/ci.yml/badge.svg)](https://github.com/snakagawax/termd/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

ターミナルで動くWYSIWYG Markdownエディタ。

カーソルがあるブロックだけ生のMarkdownが表示され、それ以外はスタイル付きでインライン描画される。プレビューペインもモード切替もない。そのまま書くだけ。

![Demo](assets/demo.gif)

## インストール

[Rust](https://www.rust-lang.org/tools/install) 1.70以上が必要。

```sh
git clone https://github.com/snakagawax/termd.git
cd termd
cargo build --release
cp target/release/termd ~/.local/bin/
```

## 使い方

```sh
termd path/to/file.md   # ファイルを開く
termd                    # ファイルピッカーを起動
```

デモファイルが同梱されている:

```sh
termd demo.md
```

## 機能

- インラインWYSIWYG -- カーソル位置のブロックだけRaw表示に切り替わる
- 見出しの視覚的階層表示（H1-H6: 背景色、左バー、太字、文字色）
- 太字、イタリック、取り消し線、インラインコード
- コードブロックのシンタックスハイライト（[syntect](https://github.com/trevp/syntect)）
- テーブルを罫線文字で整形表示
- タスクリストのチェックボックス描画
- 引用ブロックのボーダー表示
- リンクを色・下線付きで表示
- Undo / Redo
- テキスト選択（Shift+矢印、Ctrl+A）
- クリップボード（macOS pbcopy/pbpaste）
- マウス対応（クリック、ドラッグ、スクロール）
- ファイルピッカー内蔵（フィルター検索付き）
- ステータスバー（ファイル名、カーソル位置、変更状態）

## キーバインド

| キー | 操作 |
|------|------|
| Ctrl+S | 保存 |
| Ctrl+Q / Ctrl+W | 終了 |
| Ctrl+Z | 元に戻す |
| Ctrl+Y | やり直し |
| Ctrl+D | 前方削除 |
| Ctrl+A | 全選択 |
| Ctrl+C / Ctrl+X / Ctrl+V | コピー / カット / ペースト |
| Ctrl+O | ファイルピッカーを開く |
| 矢印キー | カーソル移動 |

## 仕組み

termdは[pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark)でMarkdownをブロック単位にパースする。各ブロックは2つの表示モードを持つ:

- **Rendered** -- 構文文字を隠し、スタイルを適用
- **Raw** -- 生のMarkdownをシンタックスハイライト付きで表示

カーソルがあるブロックは常にRawモード。[ratatui](https://ratatui.rs/)のダブルバッファ差分描画で切替は一瞬。テキストは[Rope](https://github.com/cessen/ropey)で保持し、挿入・削除はO(log n)。

## 構成

```
crates/
├── termd/          # バイナリ: TUIアプリ、イベントループ、キーバインド、ファイルピッカー
├── termd-core/     # ドキュメントモデル、パーサー、レンダラー、カーソル、Undo
└── termd-syntax/   # コードブロックのシンタックスハイライト（syntect）
```

## コントリビュート

コントリビュート歓迎。変更を加える前にまず Issue を立ててください。

このプロジェクトは [Conventional Commits](https://www.conventionalcommits.org/) を使用:

```
feat: 画像レンダリングを追加
fix: 空のテーブルセルを処理
docs: キーバインド表を更新
refactor: クリップボードモジュールを分離
```

## ライセンス

[MIT](LICENSE)
