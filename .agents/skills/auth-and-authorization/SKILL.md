---
name: auth-and-authorization
description: Laravel for Rust で、認証、ログインの流れ、セッション／リクエストのガード、ポリシー、権限チェックを実装する。ログイン、ユーザー登録、ログアウト、保護されたルート、ポリシー、メールアドレスの確認、パスワードリセット、ソーシャルログインを扱うときに使う。
---

# 認証と認可

詳細は、インストール済みフレームワークのドキュメント（`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で場所を確認）を参照してください：`authentication.md`、`authorization.md`、`passwords.md`、`verification.md`、`social-login.md`。

## 認証

- ユーザーモデルは `Authenticatable` を derive します（`src/app.rs` で `auth.session::<model::Users<User>>()` によってセッションガードにつながっています）。
- `PasswordHash` も `RememberToken` も `Serialize` を実装していないので、`User` では必ず両方に `#[serde(skip)]` を付けてください。これで秘密の情報が Inertia の props や JSON レスポンスに漏れるのを防げます。
- 主要な認証ページのハンドラには `#[laravel::auth::page(...)]`（例：`#[laravel::auth::page(login)]`）を付けます。付けるのはアプリが使うページだけにし、ゲストのリダイレクト、パスワードリセット、メール確認のリンクが正しいルートを指すようにします。
- ハンドラではログイン中のユーザーを `Authenticated(user): Authenticated<User>` で受け取ります（ゲストも許す場合は `Option<Authenticated<User>>` または `Auth<User>`）。ルートのグループは認証ミドルウェアで保護し、ハンドラの中で独自にセッションをチェックしないでください。
- 1つの `User` 型に対してセッションガードを1つだけ登録します。管理者などのロールは `User` 上で表し、ガードを増やすのではなくポリシーでチェックしてください。
- ログイン、パスワードリセット、メール確認のエンドポイントにはレート制限をかけます。

## 認可とポリシー

- 認証は認可ではなく、バリデーションも認可ではありません。保護されたアクションでは必ず明示的に権限をチェックしてください。テナント間の分離でレコードの存在自体を知られたくない場合は、`403` より `404` を優先します。
- ポリシーは、ユニット構造体の `impl PostPolicy` ブロックに `#[policy]` を付けて定義し、モデルのすぐ隣の `src/models/post.rs` に置きます（上からモデル、ポリシー、ファクトリの順にし、`src/models/mod.rs` から再エクスポートする）。
- `#[policy]` ブロックの中の関数はすべてアビリティ（権限）として扱われます。private なヘルパー関数は、`#[policy]` を付けない別の `impl PostPolicy` ブロックに置いてください。
- 通常のチェックは `bool` を返し、独自の拒否メッセージが必要な場合は `Access`（`Access::allow()`／`Access::deny("...")`）を返します。
- アビリティは `user.authorize(PostPolicy::update, &post).await?` でチェックします（ポリシーのメソッドを直接渡すので、名前と型がコンパイル時に確認されます）。または `ValidatesRequest::authorize` で `#[laravel::input]` 構造体に直接認可を書きます。

```rust
// src/models/post.rs（Post と PostFactory と同じファイル）
use laravel::auth::policy;

use crate::models::{Post, User};

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn update(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }
}
```
