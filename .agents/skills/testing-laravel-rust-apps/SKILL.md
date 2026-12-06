---
name: testing-laravel-rust-apps
description: HTTP フィーチャーテスト、サブシステムのフェイク、ジョブ・リスナー・スケジュール処理の直接テストを使って、Laravel for Rust アプリケーションのシンプルで価値の高いテストを書く。tests/ 配下のテストを追加・更新するときに使う。
---

# Laravel for Rust アプリケーションのテスト

正確なアサーションメソッドについては、`<docs>/testing.md`（`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で場所を確認）と、各サブシステムのガイド（`queues.md`、`mail.md`、`events.md`、`notifications.md`、`http-client.md`、`filesystem.md`）の `# Testing` セクションを参照してください。

## テストの基本的な考え方

- テストするのは自分のアプリケーションであり、フレームワークではありません。ルーティング、組み込みのバリデーションルール、ミドルウェアの仕組み、キューワーカー、`schedule:run` は動くものとし、`schedule:run` を手動で呼び出すテストや、フレームワークの内部を確かめるテストは書かないでください。
- まずはシンプルな HTTP フィーチャーテストから書きます。`app.get`、`app.post`、`app.put`、`app.patch`、`app.delete` で実際のリクエストを送り、副作用のあるサブシステムをフェイクにして、レスポンス、データベースの状態、ディスパッチされた処理をアサートします。
- ジョブ、リスナー、スケジュール処理は、それぞれ専用のテストファイルで直接テストします。スケジュールされたタスクは、スケジューラを通さずに、中のジョブや関数を専用のテストファイルから直接呼び出せるように整理してください。
- 観察できる振る舞いを、本物のテスト用データベース（クエリビルダーはモックしない）とフレームワークのフェイクを使ってテストします。テスト用のレコードは名前付きのファクトリの状態でその場で作り（例：`User::factory().unverified().create()`）、使い捨ての確認用スクリプトより本物のテストを優先してください。

### エンドポイントのカバレッジのチェックリスト

追加・変更したエンドポイントごとに、当てはまる境界をカバーします。

- 未認証のリクエスト（Web ルートならログインへリダイレクト、API ルートなら `401`）。
- 権限のない、またはテナントをまたぐリクエスト（`403`。別のテナントにレコードの存在を知られてはいけない場合は `404`）。
- 不正な入力（期待するフィールドにバリデーションエラーが出ることをアサートする）。
- 正常系（レスポンス／リダイレクトと、保存されたデータベースの状態／ディスパッチされた副作用の両方をアサートする）。

## 1. フィーチャーテスト（HTTP）

フィーチャーテストは `tests/` にリソースごとに置きます（例：`tests/posts.rs`、`tests/published_posts.rs`）。`laravel::testing::prelude::*` と `#[laravel::test]` を使います。

各テストには独立した `Application` が渡され、（`src/testing.rs` の `refresh_database()` によって）自動でロールバックされる独立したデータベースが使われます。

```rust
use app::jobs::ProcessPost;
use app::mail::PostPublished;
use app::models::{Post, User};
use laravel::{mail, queue};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_create_a_post(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();
    let mail = mail::fake();

    app.acting_as(&user)
        .post("/posts")
        .form([
            ("title", "Hello World"),
            ("body", "First post body."),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("posts", json!({
        "user_id": user.id,
        "title": "Hello World",
    }))
    .await;

    queue.assert_pushed_where::<ProcessPost>(|job| job.post.title == "Hello World");
    mail.assert_queued_where::<PostPublished>(|m| m.has_to(&user.email));

    Ok(())
}
```

### リクエストのヘルパー

- ルートの URL：`route!(posts::show, &post)?` と `.assert_redirect_to(route!(posts::index)?)`（`laravel::testing::prelude::*` で使えるので、パスの文字列を直書きしなくて済みます）。
- Web／Inertia のフォーム：`.form([("key", "value")])`（バリデーションに失敗すると、セッションのエラー付きで元のページにリダイレクトされます）。
- JSON API：`.json(json!({ ... }))`（`Accept: application/json` が付きます）。
- 認証：セッション認証は `app.acting_as(&user)`、Bearer トークンは `.token("...")`。
- Inertia のアサーション：`.assert_inertia().component("Posts/Index").has("posts")`（`docs/inertia.md#testing-pages` を参照）。
- データベースのアサーション：`app.assert_database_has`、`assert_database_missing`、`assert_database_count`、`assert_model_exists`、`assert_model_missing`。または、モデルを直接クエリして `assert_eq!` を使います。

## 2. データベース、ファクトリ、シーダー

- `src/testing.rs` の `refresh_database()` は常に有効にしておいてください。各テストは独立したデータベースのコピー上で、ロールバックされるトランザクションの中で実行されます。そのため、テーブルを手動で掃除するコードを書いたり、テストの中でテーブルを作ったりしないでください（スキーマの変更はマイグレーションで定義します）。
- アサーションに `1` のような自動採番の ID を直書きしないでください。トランザクションをロールバックしてもデータベースのシーケンスはリセットされないので、必ず作成したモデルの実際の `id` を参照します。
- テストごとのレコードは、モデルのファクトリと名前付きの状態を使ってその場で作ります（例：`User::factory().unverified().create().await?`、`Post::factory().for_(Post::user, &user).count(3).create().await?`）。こうすることで、各テストが依存するデータがはっきり分かります。各モデルのファクトリはモデルと同じファイルに置いてください。
- `app.seed(seeders::posts).await` は、テストに大きめのデータ一式が必要な場合だけ使います。ほぼすべてのテストで共通の基礎データが必要な場合は、`src/testing.rs` で `seed_once(crate::seeders::roles)` を使います。

## 3. サブシステムのフェイク

フェイクのハンドルは必ず名前付きの変数に束縛してください。`let _ = mail::fake();` はガードをすぐに破棄してフェイクが無効になるので、使ってはいけません。

| サブシステム | フェイク |
| --- | --- |
| キュー | `let queue = queue::fake();` |
| メール | `let mail = mail::fake();` |
| 通知 | `let notifications = notification::fake();` |
| イベント | `let events = event::fake();` |
| HTTP クライアント | `let http = client::fake();` |
| ファイルストレージ | `let disk = storage::fake("public");` |
| ブロードキャスト | `let broadcast = broadcast::fake();` |
| フィーチャーフラグ | `let features = feature::fake();` |
| プロセス | `let process = process::fake();` |

通知は、SMS や Slack のような配信チャネルを個別にフェイクにするより、通知全体（`notification::fake()`）をフェイクにする方を優先してください。コンテナに登録した独自のアプリケーションサービスは、リクエストを送る前に `app.swap(MyService::fake())` や `app.swap_as(...)` で差し替えます。

## 4. ジョブ、リスナー、スケジュール処理を直接テストする

ジョブ、リスナー、スケジュールされたタスクのテストは、それぞれ目的を絞った専用のテストファイルに置きます（例：`tests/jobs/process_post.rs` や `tests/process_post_job.rs`）。

### ジョブ

`app.job(...)` でジョブを1回だけ直接実行し、その結果と副作用をアサートします。

```rust
use app::jobs::ProcessPost;
use app::models::Post;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn processing_a_post_marks_it_ready(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let mail = mail::fake();

    app.job(ProcessPost { post: post.clone() })
        .await
        .assert_succeeded();

    let post = Post::find_or_fail(post.id).await?;
    assert!(post.processed_at.is_some());
    mail.assert_nothing_sent();

    Ok(())
}
```

使えるジョブの結果のアサーション：`assert_succeeded`、`assert_released`、`assert_released_after`、`assert_deleted`、`assert_failed`、`assert_failed_with::<E>()`。リトライに依存する振る舞いをテストするときは `.attempt(n)` を使います。

### スケジュールされたタスクとドメインのアクション

テストで `schedule:run` を呼び出してはいけません。代わりに、スケジュールからジョブをディスパッチするか普通の async 関数／サービスを呼ぶようにし、そのジョブ（`app.job(...)`）や関数を `_app: Application` を受け取る `#[laravel::test]` の中で直接呼び出してください（`app.travel(...)` や `app.resolve::<T>()` も使う場合は `app: Application`）。

### 時刻に依存する振る舞い

スリープする代わりに、`app.travel(25.hours())`、`app.travel_to(...)`、`app.freeze_time()`、`app.freeze_second()` を使います。

## テストの実行

```sh
cargo test
cargo test users_can_create_a_post
```
