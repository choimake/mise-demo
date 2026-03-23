# mise demo

> 開発ツールのバージョン管理・タスクランナー・環境変数管理を1つのツールで

---

## アジェンダ（30分）

| 時間 | トピック |
|------|---------|
| 0-5分 | miseとは？ |
| 5-12分 | デモ1: ツールバージョン管理 |
| 12-20分 | デモ2: タスクランナー |
| 20-27分 | デモ3: CI連携 |
| 27-30分 | まとめ・Q&A |

---

## 1. miseとは？（0-5分）

### 課題

- プロジェクトごとにRust, Terraform, Node等のバージョンが違う
- `rustup`, `tfenv`, `nvm`... ツールごとにバージョンマネージャーが違う
- Makefileは古い、タスクランナーも別途必要
- `.env` ファイル管理も別ツール

### miseの解決策

**1つの設定ファイル `mise.toml` で全部管理**

| 従来 | mise |
|------|------|
| nvm, rustup, tfenv... | `[tools]` |
| Makefile, npm scripts | `[tasks]` |
| direnv, .env | `[env]` |

### インストール

```bash
curl https://mise.run | sh
# or
brew install mise
```

---

## 2. デモ1: ツールバージョン管理（5-12分）

### mise.toml を見る

```toml
[tools]
rust = { version = "1.91.1", profile = "default" }  # rustfmt, clippy を含む
terraform = "1.14.7"
"cargo:cargo-audit" = "0.22.1"  # cargoバックエンド経由
```

### レジストリにあるツール vs ないツール

- **レジストリにあるツール**: `rust`, `terraform` のように名前だけで指定できる
  - `mise registry` で一覧を確認可能
- **レジストリにないツール**: `cargo:`, `npm:`, `pipx:` 等のバックエンドを明示すれば何でも入る
  - 例: `"cargo:cargo-audit"`, `"npm:prettier"`, `"pipx:black"`

```bash
# レジストリを検索
mise registry | grep terraform

# cargo バックエンドでインストールされたツールも確認できる
mise ls

# コマンドを明示的に mise 管理下で実行
# (shell activate 済みなら `mise x --` は不要)
mise x -- cargo audit --version
```

### 実演

```bash
# ツールをインストール
mise install

# インストール済みツール一覧
mise ls

# バージョン確認（shell activate していなくても動く）
mise x -- rustc --version
mise x -- terraform --version

# 別バージョンに切り替える（ライブデモ）
mise use rust@1.85
mise x -- rustc --version  # -> 1.85.x
mise use rust@1.91.1  # 戻す
```

### 環境変数も管理

```toml
[env]
RUST_BACKTRACE = "1"
PROJECT_ENV = "demo"
```

```bash
mise x -- sh -c 'echo $PROJECT_ENV'    # -> "demo"
mise x -- sh -c 'echo $RUST_BACKTRACE' # -> "1"
```

---

## 3. デモ2: タスクランナー（12-20分）

### タスク一覧を確認

```bash
mise tasks
```

### 基本的なタスク実行

```bash
# Rustビルド
mise run build

# テスト
mise run test

# ビルド + 実行を一発で（mise-tasks/dev）
mise run dev
# -> 🔨 Building...
# -> 🚀 Running...
# -> Hello, mise! Managed by mise.
# -> Environment: demo           <- [env] で定義した値が使われている
```

### 依存タスクの実行

```toml
[tasks.check]
description = "fmt + lint + test を一括実行"
depends = ["fmt", "lint", "test"]
```

```bash
# fmt / lint / test をまとめて実行
mise run check
```

### タスク定義のポイント

```toml
# sources/outputs でキャッシュ（変更がなければスキップ）
[tasks.build]
run = "cargo build"
sources = ["src/**/*.rs", "Cargo.toml"]
outputs = ["target/debug/mise-demo"]

# depends で関連タスクをまとめて実行
[tasks.check]
depends = ["fmt", "lint", "test"]
```

### ファイルベースタスク（mise-tasks/）

複数行のスクリプトは `mise-tasks/` ディレクトリに実行可能ファイルとして配置できる。

```bash
#!/usr/bin/env bash
#MISE description="CI で実行する全チェック"

set -euo pipefail
echo "🎨 Formatting..."
cargo fmt --check
echo "📎 Linting..."
cargo clippy -- -D warnings
# ... 以下略
```

```bash
# ファイル名がタスク名になる
mise run dev  # mise-tasks/dev (ビルド + 実行)
mise run ci   # mise-tasks/ci (CI用の全チェック)
```

**メリット**: 構文ハイライト、リント、エディタサポート、複雑なロジックも書きやすい

---

## 4. デモ3: CI連携（20-27分）

### ローカルとCIの一貫性

**問題**: ローカルで動くのにCIで動かない

**解決**: `mise.toml` を信頼の源泉（Single Source of Truth）にする

### GitHub Actions設定

```yaml
steps:
  - uses: actions/checkout@v4

  - uses: jdx/mise-action@v4
    with:
      install: true
      cache: true

  - run: mise ls        # ローカルと同じバージョン
  - run: mise run ci    # ローカルと同じコマンド（mise-tasks/ci）
```

### ポイント

- `jdx/mise-action@v4` でmise環境を自動構築
- `mise.toml` に書かれたバージョンがCIでも使われる
- `mise run` でローカルと同じコマンドを実行
- `cache: true` でインストール済みツールをキャッシュ

---

## 5. まとめ（27-30分）

### miseで統一できるもの

| 従来 | mise | 設定 |
|------|------|------|
| nvm, rustup, tfenv... | ツールバージョン管理 | `[tools]` |
| Makefile, npm scripts | タスクランナー | `[tasks]` |
| direnv, .env | 環境変数管理 | `[env]` |

### 導入のステップ

1. `brew install mise` でインストール
2. `mise.toml` をプロジェクトルートに作成
3. `[tools]` でバージョンを固定
4. `[tasks]` でよく使うコマンドを定義
5. CIに `jdx/mise-action` を追加

### リンク

- 公式: https://mise.jdx.dev
- GitHub: https://github.com/jdx/mise
- Action: https://github.com/jdx/mise-action
