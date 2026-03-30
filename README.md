# ratatui-tutorial

[Ratatui](https://ratatui.rs/) 0.30 系を使ったターミナル UI（TUI）の学習用サンプルです。Zenn 記事「Rust の TUI Ratatui を使ってみる」の補助リポジトリとして用意しています。

## 必要環境

- **Rust**: `rustc` **1.86.0 以上**（Ratatui 0.30 の MSRV に合わせています）
- **ターミナル**: macOS / Linux / WSL など、対話的な TTY 上で実行してください（SSH のローカル端末でも可）。

次でバージョンを確認できます。

```bash
rustc --version
```

## セットアップ

リポジトリを取得したディレクトリで依存関係を取得・ビルドします。

```bash
cargo build
```

すべてのサンプルバイナリをまとめてビルドする場合:

```bash
cargo build --bins
```

## サンプル一覧（ソースと実行コマンド）

ファイル名がそのまま `cargo run --bin <名前>` の `<名前>` になります。

| バイナリ名 | ソースファイル | 内容 |
|------------|----------------|------|
| `01_hello` | [`src/bin/01_hello.rs`](src/bin/01_hello.rs) | 最小例: `init` / `restore`、描画ループ、キーで終了 |
| `02_layout` | [`src/bin/02_layout.rs`](src/bin/02_layout.rs) | `Block` / `Paragraph` と上下レイアウト |
| `03_counter` | [`src/bin/03_counter.rs`](src/bin/03_counter.rs) | 状態を持つカウンタ（`+` / `-`） |
| `04_mousefood_mock` | [`src/bin/04_mousefood_mock.rs`](src/bin/04_mousefood_mock.rs) | おまけ: Mousefood + `MockDisplay`（ターミナルではないバックエンド） |

### 実行例

```bash
cargo run --bin 01_hello
cargo run --bin 02_layout
cargo run --bin 03_counter
cargo run --bin 04_mousefood_mock
```

### キー操作（ターミナル向けサンプル）

| バイナリ | 操作 |
|----------|------|
| `01_hello` | **q** または **Esc** で終了 |
| `02_layout` | **q** または **Esc** で終了 |
| `03_counter` | **+** / **=** で加算、**-** / **_** で減算、**q** または **Esc** で終了 |
| `04_mousefood_mock` | 対話なしで 1 フレーム描画して終了（ディスプレイ出力は `MockDisplay` 内） |

## 依存クレート（抜粋）

| クレート | 役割 |
|----------|------|
| [ratatui](https://crates.io/crates/ratatui) 0.30.0 | TUI ウィジェット・レイアウト（デフォルトで crossterm バックエンド） |
| [crossterm](https://crates.io/crates/crossterm) | ターミナル入出力・キーイベント |
| [color-eyre](https://crates.io/crates/color-eyre) | エラー表示の整形 |
| [mousefood](https://crates.io/crates/mousefood) | 組み込み向け [embedded-graphics](https://docs.rs/embedded-graphics) バックエンド |

## おまけ: Mousefood（組み込み・ディスプレイ向け）

ターミナル向けの TUI は **crossterm** で端末を制御します。一方、[Mousefood](https://ratatui.rs/ecosystem/mousefood/) は Ratatui を **ピクセルバッファ付きディスプレイ**（LCD や e-paper 等）向けに描画するためのバックエンドです。`no_std` 環境での利用も想定されています。

このリポジトリの `04_mousefood_mock` は、実ハードの代わりに **MockDisplay** に 1 フレーム描画するだけの短い例です。起動方法は **crossterm 版と異なり**、`ratatui::init()` / `restore()` ではなく `Terminal::new(EmbeddedBackend::…)` を使います（[`src/bin/04_mousefood_mock.rs`](src/bin/04_mousefood_mock.rs) 参照）。

詳細は次を参照してください。

- [Embedded | Ratatui](https://ratatui.rs/ecosystem/mousefood/)
- [mousefood on docs.rs](https://docs.rs/mousefood/latest/mousefood/)
- [Using no_std | Ratatui](https://ratatui.rs/concepts/no-std/)
- [Backends | Ratatui](https://ratatui.rs/concepts/backends/)

ウィンドウでシミュレーションする例は [mousefood の simulator 例](https://github.com/ratatui/mousefood/tree/main/examples/simulator) を参照してください。

## 参考リンク

- [Ratatui 公式サイト](https://ratatui.rs/)
- [インストール手順](https://ratatui.rs/installation/)
- [API ドキュメント（docs.rs）](https://docs.rs/ratatui/latest/ratatui/)
- [GitHub: ratatui/ratatui](https://github.com/ratatui/ratatui)

## ライセンス

サンプルコードのライセンスはリポジトリ管理者の方針に従ってください（未指定の場合は MIT 等の明示を推奨します）。
