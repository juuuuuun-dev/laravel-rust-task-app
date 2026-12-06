# Laravel for Rust アプリケーション

これは Inertia + React + TypeScript + Tailwind のフロントエンドを持つ、フルスタックの Laravel for Rust アプリケーションです。

## プロジェクトの構成

- `src/app.rs` — アプリケーション設定（`Application::configure()`）、マイグレーション、認証、ルーティング、ミドルウェア。
- `src/routes/` — ルート定義（`web.rs`、`api.rs`、`channels.rs`）。
- `src/http/handlers/` — リソースごとに整理されたリクエストハンドラ。
- `src/http/middleware/` — アプリケーションのミドルウェア（`HandleInertiaRequests` を含む）。
- `src/models/` — データベースモデルとファクトリ。
- `src/config/` — アプリケーション設定用の構造体。
- `src/console/` — コンソールコマンド。
- `src/events/` と `src/listeners/` — アプリケーションのイベントとリスナー。
- `database/migrations/` — SQL マイグレーション。
- `resources/js/pages/` — Inertia の React ページコンポーネント。
- `tests/` — フィーチャーテストおよび個々のコンポーネントのテスト（`#[laravel::test]`）。

## コマンド

- テストの実行：`cargo test`（名前で絞り込む場合、例：`cargo test posts`）
- アプリのコマンド実行：`laravel <command>`（例：`laravel route:list`、`laravel list`、`laravel migrate`）。`laravel` CLI が未インストールの場合は `cargo run -- <command>`
- Rust のリント：`cargo clippy --all-targets`
- Rust のフォーマット：`cargo fmt`
- フロントエンドの型チェック：`npm run types:check`
- フロントエンドのリント／フォーマット：`npm run check` / `npm run check:fix`
- フロントエンドのテスト実行：`npm run test`（監視モードは `npm run test:watch`）
- フロントエンドアセットのビルド：`npm run build`（SSR の場合は `npm run build:ssr`）

## 規約

- まずインストール済みのフレームワークのドキュメントを確認すること。Laravel for Rust の API を Laravel PHP や他の Rust フレームワークから推測してはいけません。インストールされている `laravel-rust` のバージョンに対応する正確な Markdown ドキュメントを探し、読むには `writing-laravel-rust-apps` スキルを使ってください。
- 新しいコードを追加する前に、同じディレクトリ内の既存のファイルを確認し、アプリケーションの既存のパターンに合わせること。新しいフォルダを作ることには慎重になり——ドメインごとに整理し、モデルのファクトリとポリシーはそのモデルと同じファイルに置き、イベントやリスナーの小さな集まりは1つずつ別ファイルに分けるのではなく、まとめておくこと。
- ハンドラは軽量でリソース指向に保ち、標準的な CRUD アクション（`index`、`show`、`create`、`store`、`edit`、`update`、`destroy`）を使うこと。これらの動詞に当てはまらない操作がある場合は、既存のリソースにカスタムの動詞関数を追加するのではなく、専用のサブリソースハンドラモジュールを作ること。
- 表現力があり、直接的で、イディオマティックな Rust を書くこと。間接参照の層（投機的なリポジトリや抽象的なラッパーなど）よりも、明確なドメイン名、短く凝集度の高い関数、浅い構造を優先すること。コメントは控えめに使い——自明でない「なぜ」を説明する場合のみ使用し、コードが何をしているかを説明するためには使わないこと。
- テストは単純にし、アプリケーションの振る舞いに焦点を当てること。サブシステムのフェイク（`queue::fake`、`mail::fake` など）を使って HTTP フィーチャーテスト（`app.get`、`app.post` など）を書き、ジョブ・リスナー・スケジュールされたロジックはそれぞれ専用のテストファイルで直接テストすること。使い捨てのスクリプトではなく、実際のテストで変更を検証し、フレームワーク自体の動作はテストしないこと。

## スキル

次の領域の作業をする際は、`.agents/skills/` 配下の該当するスキルを読み込むこと。

- `writing-laravel-rust-apps` — バージョンに対応したフレームワークのドキュメントの探し方、アプリケーション構成、リソースハンドラ、アクション関数、Rust のスタイル。
- `database-and-models` — モデル、型付きクエリ、リレーション、前方向のみのマイグレーション、スキーマビルダー、ファクトリ。
- `validation-and-input` — 型付きリクエストボディ（`Valid<T>`）、クエリ構造体（`Query<T>`）、認可フック、カスタムルール。
- `auth-and-authorization` — セッション／リクエストの認証、認証ページ、`#[policy]` 構造体、権限チェック。
- `queues-and-workflows` — キューイングされたジョブ、永続的なワークフロー、イベント、リスナー、スケジュールされたタスク。
- `testing-laravel-rust-apps` — フィーチャーテストの書き方、データベース／ファクトリ／シーダーの設定、サブシステムのフェイク、ジョブとスケジュールされたコードの直接テスト。
- `inertia-frontend` — Inertia v3 + React + TypeScript のページ、フォーム、共有 props、Vite Plus アセットの構築。
