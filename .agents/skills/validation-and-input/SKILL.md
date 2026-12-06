---
name: validation-and-input
description: Laravel for Rust で、リクエストボディ、クエリ文字列、フォーム、アップロード、カスタムルールのバリデーションを行う。入力構造体やクエリ構造体を定義するとき、リクエストをバリデーションするとき、PATCH での更新を扱うとき、カスタムバリデーションルールを書くときに使う。
---

# バリデーションと型付きのリクエスト入力

ルールの一覧、入れ子・リストのバリデーション、カスタムメッセージ、カスタムルールの API については、`<docs>/validation.md` と `<docs>/requests.md`（`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で場所を確認）を参照してください。

## 基本ルールとハマりどころ

- Axum の `Form<T>`、`Json<T>`、`Query<T>` エクストラクタは使わないでください。Laravel のエラー処理を通らず、プレーンテキストで応答してしまいます。ボディには必ず Laravel の `Valid<T>`（`#[laravel::input]`）、クエリ文字列には `Query<T>`（`#[laravel::query]`）を使います。
- ボディの入力とクエリ文字列は厳密に分かれています。`Valid<T>` と `request.parse()` はリクエストボディだけを読み、`Query<T>` と `request.query()` はクエリ文字列だけを読みます。
- `Valid<T>` はリクエストボディを消費するため、ハンドラの最後の引数にする必要があります。バリデーション済みの入力と `Request` の両方が必要な場合は、両方を受け取るのではなく、最後の引数に `ValidRequest<T>` を受け取ってください。
- リクエストからバリデーションするすべての `#[laravel::input]` 構造体は、`#[validate(anyone)]`、`#[validate(authenticated)]`、または `ValidatesRequest::authorize` フックで、誰が送信してよいかを宣言する必要があります。省略するとコンパイルに失敗します。
- `#[validate(...)]` のルールの引数はカッコで書きます（例：`max_length(255)`、`min_value(1)`、`unique(Post::title)`、`exists(Post::id)`）。Rust のフィールドの型で保証されるので、`string` や `integer` のような型のルールは不要です。
- フォームがモデルに書き込む場合は `fills = Model`（`#[laravel::input(fills = Post)]`）を付けます。こうすると `create!(Post { ..form })` は宣言されたフィールドだけを埋め、余分に送られてきたフィールドは無視します。
- NULL を許すフィールドには `Option<T>` を使います（空のテキスト入力は、既定のミドルウェアによって前後の空白が削られ `null` に変換されます）。`PATCH` や部分更新のフォームで、「フィールドがない」は「今の値を保つ」、`null` は「値を消す」という意味にしたい場合は `Sometimes<T>` を使います。
- 金額や正確な小数の値には `laravel::numeric::Decimal` を使います（`f64` は使わない）。
- 絞り込み・検索の構造体には `#[laravel::query]` を付け、`Query<T>` で取り出します。フォールバックのあるフィールド（`Option<T>`、`#[default]`、`#[default = value]`）は寛容で、不正な値や空のクエリパラメータはページをエラーにせず、フォールバックの値に戻ります。
- 1か所でしか使わないカスタムルールは、それを使うハンドラのファイルに置きます。再利用する `ValidationRule` の実装は `src/rules.rs` または `src/rules/` に置きます。

```rust
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct StorePost {
    #[validate(required, max_length(255), unique(Post::title))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

#[laravel::query]
pub struct PostFilters {
    pub search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

pub async fn store(Valid(form): Valid<StorePost>) -> laravel::Result<Redirect> {
    let post = create!(Post { ..form }).await?;

    Ok(redirect!(show, &post))
}
```
