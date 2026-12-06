---
name: database-and-models
description: Laravel for Rust で、モデル、リレーション、型付きクエリ、マイグレーション、スキーマ変更、ファクトリを作る。src/models/ 配下のモデルを作成・変更するとき、database/migrations/ 配下にマイグレーションを書くとき、データベースにクエリを投げるとき、ファクトリを定義するときに使う。
---

# データベース、モデル、マイグレーション

API の詳細は、インストール済みフレームワークのドキュメント（`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で場所を確認）を参照してください：`models.md`、`model-relationships.md`、`migrations.md`、`schema.md`、`queries.md`、`pagination.md`、`factories.md`、`database.md`。

## モデルとリレーション

- モデルの構造体には `#[model]` を付けます。このマクロは `Clone`、`Debug`、`Serialize` を自動で derive するので、自分で重ねて derive しないでください。
- データベースに既定値がある列には `#[default]` を付けます。こうすると `create!` でその列を省略でき、データベースが割り当てた値が返ってきます。NULL を許す列は `Option<T>` で包みます。
- 各モデル、そのモデル専用の enum、認可ポリシー、ファクトリは同じ `src/models/<model>.rs` ファイルにまとめ（上からモデル、ポリシー、ファクトリの順）、`src/models/mod.rs` から再エクスポートします。
- 絞り込みと並べ替えには型付きのモデル列を使い（`Post::votes.gt(100) & Post::published_at.is_not_null()`、`Post::published_at.desc()`）、列名と型がコンパイル時にチェックされるようにします。
- レコードの書き込みには `create!` と `update!` を使い、リクエストのデータには `#[laravel::input(fills = Post)]` の fill 構造体を使って、信頼できないフィールドが一括代入されないようにします。
- Laravel for Rust のリレーション（`#[belongs_to]`、`#[has_many]`、`#[has_one]`、`#[belongs_to_many]`）は遅延読み込み（Lazy Load）されません。必要なものは `.with(...)` で Eager Load する（例：`.with((Post::user, Post::comments))`）か、`post.comments()` で明示的にクエリしてください。
- 件数を数えるだけのためにリレーション全体を読み込まず `with_count` を使い、大きなデータセットはすべてメモリに読み込まずチャンクに分け、ページネーションには決定的な `order_by` を組み合わせてください（順序が重要な場合は `Post::id.desc()` のような一意なタイブレーカーを追加する）。
- 信頼できない入力を生の SQL に埋め込まないでください。パラメータをバインドし、ユーザーが選ぶソート列は許可リストで制限します。

```rust
// src/models/post.rs
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Comment, User};

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    #[default]
    pub votes: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub comments: HasMany<Comment>,
}
```

## マイグレーションとスキーマ

- マイグレーションは `laravel make:migration create_posts_table`（または `cargo run -- make:migration ...`）で作成します。マイグレーションは `database/migrations/` にある Rust ファイルで、`build.rs` を通してバイナリに組み込まれます。
- マイグレーションは前方向のみです。`down` 関数やロールバックのコマンドはありません。共有環境や本番環境ですでに実行されたマイグレーションは、編集も名前変更もせず、新しい前方向のマイグレーションを書いてください。デプロイ前のローカル開発中であれば、まだ出していないマイグレーションを編集し、`laravel migrate:fresh` で作り直してかまいません。
- 既定では `&mut AnyTransaction<'_>` を受け取り、Laravel がマイグレーションをトランザクションの中で実行するようにします。`&AnyConnection` を受け取るのは、トランザクション内で実行できない文（PostgreSQL のインデックスの並行作成や、バッチでの埋め戻しなど）がある場合だけにしてください。
- MySQL と MariaDB では DDL 文が暗黙的にコミットされます。MySQL を対象にする場合は、テーブルの変更を1つずつ別のマイグレーションファイルに分けてください。
- フレームワークが管理するテーブルは、スキーマを手書きせず組み込みのマクロを使います：`laravel::cache::tables!()`、`laravel::feature::table!()`、`laravel::queue::tables!()`、`laravel::session::table!()`、`laravel::workflow::tables!()`。

```rust
// database/migrations/2026_10_27_143000_create_posts_table.rs
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["user_id", "published_at"]);
        })
        .await
}
```
