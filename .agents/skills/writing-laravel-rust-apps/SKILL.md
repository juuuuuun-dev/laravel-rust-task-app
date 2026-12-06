---
name: writing-laravel-rust-apps
description: インストール済みフレームワークの Markdown ドキュメント、リソース指向のハンドラ、Laravel for Rust らしい書き方に沿って、Laravel for Rust のアプリケーションコードを作成・リファクタリングする。機能、ルート、ハンドラ、モデル、マイグレーション、バリデーション、ジョブ、メール、イベント、スケジュールなど、バックエンドのアプリケーションコードを追加・変更するときに使う。
---

# Laravel for Rust アプリケーションの書き方

## 1. インストール済みフレームワークのドキュメントを確認する

`laravel-rust` クレートには、このアプリケーションが依存している正確なバージョンの Markdown ドキュメントが一式同梱されています。フレームワークの API を使う・変更する前には必ず該当するガイドを確認し、Laravel PHP や他の Rust フレームワークから推測しないでください。

このプロジェクトのドキュメントディレクトリは次のコマンドで探せます。

```sh
.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh
```

全体の目次は `<docs>/documentation.md` から始めるか、必要なガイドを直接開いてください。

| トピック | ガイド |
| --- | --- |
| アプリの構成、設定、prelude | `structure.md`、`configuration.md`、`prelude.md` |
| ルーティング、ハンドラ、ミドルウェア、リクエスト、レスポンス | `routing.md`、`handlers.md`、`middleware.md`、`requests.md`、`responses.md`、`urls.md` |
| バリデーションとエラー | `validation.md`、`errors.md` |
| モデル、リレーション、ファクトリ、クエリ、マイグレーション | `models.md`、`model-relationships.md`、`factories.md`、`queries.md`、`migrations.md`、`pagination.md` |
| 認証、認可、メール確認、パスワード | `authentication.md`、`authorization.md`、`verification.md`、`passwords.md` |
| キュー、イベント、メール、通知、スケジュール、ワークフロー | `queues.md`、`events.md`、`mail.md`、`notifications.md`、`scheduling.md`、`workflows.md` |
| キャッシュ、セッション、ストレージ、HTTP クライアント、レート制限 | `cache.md`、`session.md`、`filesystem.md`、`http-client.md`、`rate-limiting.md` |
| Inertia、ビュー、head メタデータ | `inertia.md`、`views.md`、`head.md` |
| 時刻、文字列、コンソールコマンド | `time.md`、`strings.md`、`console.md` |
| テスト | `testing.md` |

## 2. コードの考え方とファイル構成

Laravel が重視する「分かりやすさ」と「開発者の使いやすさ」に沿って、Rust らしいコードを書きます。

- コードを書く前に、隣にあるファイル（近くのハンドラ、モデル、テスト）を確認し、同じことをする2つ目の方法を持ち込まず、アプリケーションで確立されたパターンに従ってください。
- 型にはドメインの名詞、操作には動詞、真偽を返すものには `is_`、`has_`、`can_`、`should_` を使って名前を付けます（`Post::published()`、`send_welcome_email`、`is_expired`）。汎用的・省略した名前（`process`、`handle_data`、`mgr`）は避けてください。モジュールやレシーバが文脈を示している場合は、関数名を短く保ちます。
- 高レベルな操作を先に書き、それが呼び出す private なヘルパーをその後に置いて、ファイルがアルファベット順ではなく上から下へ読めるようにします。コードはそれを所有するドメインに置き、何でも入れる `helpers`、`common`、`utils` モジュールは避けてください。
- ヘルパー関数やメソッドに切り出すのは、その名前で呼び出し側が分かりやすくなる、意味のあるポリシーや判断を切り離せる、本当の重複をなくせる、明確な境界を示せる、といった場合です。行数制限に合わせるための機械的な切り出しはせず、分割すると処理の順序が見えにくくなったり、途中の状態をまとめて渡す必要が出たりする場合は、順序のある手順をまとめたままにしてください。「呼び出し側がより分かりやすい説明になるのか、単に短くなるだけなのか」を自問してください。
- 推測に基づく抽象化よりも、モデルへの直接のクエリ、具体的な型、見通しのよい制御フローを優先します。早期リターンのガードと `?` を使ってメインの処理を平坦に保ち、密な式よりも分かりやすい場合は明示的な `match`／`if` の分岐を残し、本当に今すぐ必要な場合を除いてリポジトリトレイトやマネージャーのラッパーは避けてください。
- 段落のように1行の空行を使って論理的な段階（準備、ガード、メインの処理、最後の戻り値）を区切ります。密接に関連する行はまとめ、ブロックの直後・直前に空行を入れないでください。
- コメントは控えめに、ほとんど書かないでください。分かりやすい名前と小さな関数でコードを説明させ、ブロックが何をしているかを説明するだけのコメントは書きません。外部 API の癖や分かりにくい不変条件のように、自明でない「なぜ」のためにどうしても `//` の実装コメントが必要な場合は、`...` で終わる簡潔な1行にしてください。
- 新しいフォルダやファイルを作ることには慎重になってください。モジュールを分けるのは、行数が増えたときではなく、異なる責務を持つようになったときです。また、Rust では1ファイルに1つの型である必要はありません。
  - モデル、そのモデル専用の enum、認可ポリシー、ファクトリは同じモデルファイル（例：`src/models/post.rs`）にまとめ、上からモデル、ポリシー、ファクトリの順に並べます。
  - 関連するイベントはドメインごとに1つのファイルにまとめます。アプリにイベントやリスナーが数個しかないなら、1つの `events` ファイルや `listeners` ファイルにまとめておいてまったく問題ありません。ドメインごとのファイルに分けるのは、ファイルが実際に大きくなってからにしてください。
  - スケルトンのディレクトリ構成に従い、ドメインごとにきれいに整理します。頼まれていないドキュメントファイルは作らないでください。

### 何をどこに置くか

| 対象 | 置き場所 |
| --- | --- |
| ルートとレートリミッター | `src/routes/`（`web.rs`、`api.rs`、`channels.rs`）。グローバルなレートリミッターは `src/app.rs` |
| リソースハンドラ | `src/http/handlers/` |
| 再利用する HTTP ミドルウェア | `src/http/middleware/` |
| カスタムバリデーションルール | 1か所でしか使わないならハンドラのファイル内。再利用するなら `src/rules.rs` または `src/rules/` |
| モデル、ファクトリ、ポリシー | `src/models/`（各モデルのファクトリ、enum、ポリシーはそのモデルのファイルに置く） |
| 再利用するドメインのアクション | `src/actions/`（増えてきたらドメインごとにまとめる。例：`src/actions/billing/`） |
| キューに入れるジョブとジョブのミドルウェア | `src/jobs/` |
| ワークフロー | `src/workflows/` |
| メール（Mailable） | `src/mail/` |
| 通知 | `src/notifications.rs`（多い場合は `src/notifications/`） |
| イベントとリスナー | `src/events/` と `src/listeners/` |
| フィーチャーフラグ | `src/features.rs` |
| コンソールコマンドとスケジュール | `src/console/`（スケジュールは `src/console/mod.rs`） |
| コンテナのサービスと API クライアント | `src/services/` |
| 共有の値オブジェクト、enum、カスタムエラー、カスタムドライバー | `src/support/`（必要に応じてドメインごとに整理する。例：`src/support/billing/`） |

## 3. リソース指向の軽量なハンドラ

`src/http/handlers/` はリソースごとに整理し、各モジュールは標準的な CRUD アクションに絞ります（ルートを個別に登録する場合も、グループで登録する場合も同じです）。

- `index` — リソースの一覧
- `create` — 作成フォームの表示
- `store` — バリデーションしてリソースを作成
- `show` — 1件のリソースの表示
- `edit` — 編集フォームの表示
- `update` — バリデーションしてリソースを更新
- `destroy` — リソースの削除

### 独自の動詞ではなくサブリソースに切り出す

操作がこの7つのアクションに当てはまらない場合は、既存のハンドラモジュールに `publish`、`archive`、`resend` のような独自の動詞を追加するのではなく、新しいリソースモジュールを作ります。

- 投稿の公開 → `src/http/handlers/published_posts.rs`（`store`、`destroy`）
- プロジェクトのアーカイブ → `src/http/handlers/project_archives.rs`（`store`、`destroy`）
- 招待の再送 → `src/http/handlers/invitation_resends.rs`（`store`）
- 請求書のエクスポート → `src/http/handlers/invoice_exports.rs`（`store`、`show`）

こうすることで、どのハンドラモジュールも小さく、予測しやすく、見通しやすくなります。

### ハンドラを薄く保つ

ハンドラは、HTTP のやり取りを短くまとめたものとして読めるようにします。

1. 型付きの入力をハンドラの引数で受け取る：ルートモデルバインディング（`post: Post`）、バリデーション済みのボディ入力（`#[laravel::input]` を付けた `Valid(input): Valid<NewPost>`。ボディのみ。または `request.parse()`）、クエリパラメータ（`#[laravel::query]` を付けた `Query(filters): Query<PostFilters>`。クエリ文字列のみ。または `request.query()`）、認証済みユーザー（`Authenticated(user): Authenticated<User>`）、コンテナのサービス（`Inject(billing): Inject<Billing>`）。
2. ポリシー／ゲート、または入力構造体の `#[validate(...)]` ルールで認可する。
3. 処理を実行する：モデルの操作（`create!`、`update!`、`delete`）、目的を絞ったドメインの関数／サービス、またはジョブ／イベント／メールのディスパッチ。
4. レスポンスを返す：`inertia::render(...)`、`redirect!(...)`、または JSON。

再利用する複数ステップのドメイン操作は、`src/actions/` 配下の単一目的のアクションに移します（必要に応じてドメインごとにまとめる。例：`src/actions/billing/`）。外部 API の呼び出しや時間のかかる副作用は、ハンドラの本体を大きくせず、ジョブ（`src/jobs/`）やサービス（`src/services/`）に移してください。

```rust
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct NewPost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

pub async fn index() -> laravel::Result<Page> {
    let posts = Post::latest().get().await?;

    Ok(inertia::render("Posts/Index", props! { posts }))
}

pub async fn show(post: Post) -> Page {
    inertia::render("Posts/Show", props! { post })
}

pub async fn store(Valid(input): Valid<NewPost>) -> laravel::Result<Redirect> {
    let post = create!(Post { ..input }).await?;

    Ok(redirect!(show, &post))
}
```

### アクション関数

複数ステップのドメイン操作をハンドラ・ジョブ・コマンドで再利用する場合や、ハンドラが読みにくくなる場合は、`src/actions/`（または `src/actions/billing/` のようなドメインのサブモジュール）配下に普通の async 関数として切り出します。空の構造体で包まずに直接関数を書き、ドメインごとにまとめる場合は名詞の重複を省いて、呼び出し側がすっきり読めるようにします（例：`actions::posts::publish_post(post)` ではなく `actions::posts::publish(post)`）。

```rust
// src/actions/publish_post.rs
use laravel::model::update;
use laravel::prelude::*;

use crate::events::PostPublished;
use crate::models::Post;

pub async fn publish_post(mut post: Post) -> laravel::Result<Post> {
    update!(post { published_at: laravel::now() }).await?;

    PostPublished { post_id: post.id }.dispatch().await?;

    Ok(post)
}
```

あとはハンドラ、ジョブ、コマンドからすっきり呼び出します。

```rust
pub async fn store(post: Post) -> laravel::Result<Redirect> {
    let post = actions::publish_post(post).await?;

    Ok(redirect!(posts::show, &post))
}
```

## 4. スケジュール処理とバックグラウンドジョブの整理

スケジュールされたタスクのコールバックは薄く保ちます。スケジューラからはジョブや普通の async 関数／サービスのメソッドを指すようにし、中のロジックをスケジューラを通さずに直接呼び出し・テストできるようにしてください。

## 5. クエリ、セキュリティ、フレームワークの定石

- 一覧を表示するときはリレーションを Eager Load し、件数を数えるだけのためにリレーション全体を読み込まず件数（`with_count`）を使い、大きなデータセットはチャンクに分け、ページネーションには必ず決定的な `ORDER BY` を組み合わせてください（必要に応じて `id` のような一意なタイブレーカーを含める）。
- 認証は認可ではなく、バリデーションも認可ではありません。保護されたアクションはポリシーやゲートで明示的に認可してください（テナント間の分離でレコードの存在自体を知られたくない場合は `403` より `404` を優先）。信頼できない入力を生の SQL に埋め込まず（必ずパラメータをバインドし、ユーザーが選ぶソート列は許可リストで制限する）、環境変数はハンドラのあちこちで読まず `src/config/` を通して読んでください。
- `Valid<T>` はリクエストボディを消費するため、ハンドラの最後の引数にします（`Request` も必要な場合は `ValidRequest<T>` を使う）。リクエストでバリデーションするすべての `#[laravel::input]` 構造体には、`#[validate(anyone)]`、`#[validate(authenticated)]`、または `authorize` フックを宣言してください。
- ハンドラとルートでは `use laravel::prelude::*;` を優先して使います。何が含まれているかは `docs/prelude.md` を確認してください。
- 現在時刻は必ず `laravel::now()` で取得してください（`SystemTime::now()` や `ZonedDateTime::now()` は使わない）。そうすることで、テストで `app.travel(...)` を使って時刻を制御できます。
- 期間は `5.minutes()`、`30.seconds()`、`24.hours()` のような読みやすいヘルパーで渡します。
- オプションのフレームワーク機能（`database-postgres`、`database-sqlite`、`database-mysql`、`redis`、`sqs`、`s3`、`ses`、`opentelemetry`）は、`Cargo.toml` の `laravel-rust` の Cargo feature です。オプションのドライバーを使う前に `Cargo.toml` を確認してください。
- `Cargo.toml` の `[lib] name = "app"` はそのままにしてください。テストはアプリケーションの型を `app::*` からインポートします。
- ルート、ミドルウェア、認証ガード、マイグレーション、スケジュールされたタスク、プロバイダーは `src/app.rs` で登録します。
