---
name: queues-and-workflows
description: Laravel for Rust で、キューに入れるジョブ、永続的なワークフロー、イベント、リスナー、スケジュールされたタスク、並行するバックグラウンド処理を作る。ジョブ、ワークフロー、イベント、リスナー、スケジュールされたタスクを追加するときに使う。
---

# キュー、ワークフロー、イベント、スケジュール

詳細は、インストール済みフレームワークのドキュメント（`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で場所を確認）を参照してください：`queues.md`、`workflows.md`、`events.md`、`scheduling.md`、`tasks.md`。

## 適切な仕組みを選ぶ

- リクエストのスレッドから切り離し、リトライと永続性を持たせて実行したい処理（Webhook の送信、アップロードの処理、エクスポートの生成など）には、キューに入れるジョブ（`src/jobs/`）を使います。
- 何時間・何日にもわたる、ステップの間に待機する、外部からのコールバックや Webhook を待って一時停止する、といった長時間かかる複数ステップの処理には、ワークフロー（`src/workflows/`）を使います。
- 主となる処理から副作用を切り離したい場合は、イベント（`src/events/`）と `#[listener]` 関数（`src/listeners/`）を使います（例：`OrderPlaced` をきっかけに領収書メールの送信と監査ログの記録を行う）。
- クラッシュ時の永続性やリトライが不要な、プロセス内の軽い並行処理には `laravel::task`（`tasks.md`）を使います。

## 重大なハマりどころと規約

- Laravel は `#[job]`、`#[workflow]`、`#[listener]`、`#[command]`、`#[schedule]` をクレート全体から自動で見つけますが、それは Rust がコンパイルするモジュールの中**だけ**です。新しいモジュールは必ず `src/lib.rs` に、サブモジュールは `mod.rs` に宣言してください。`mod` の行を書き忘れると、Rust は警告なしにそのファイルを無視し、中のものは何も実行されません。
- ジョブ、ワークフロー、イベントの構造体には、所有した値や ID を持たせてください（借用した参照は持たせない）。ジョブとワークフローには `Queueable` を、イベントには `Event` を derive します。
- データベースを使うキューやワークフローを使う場合は、`laravel::queue::tables!()` や `laravel::workflow::tables!()` を使ったマイグレーションを追加してください（新しいアプリケーションには、既定ではワークフロー用のテーブルが含まれていません）。
- ワークフローでは、再実行（リプレイ）しても `handle` の結果が変わらないようにします。副作用や結果が毎回変わりうる読み取りはすべて `run.step("name", ...)` の中に入れ、待機は `run.sleep(...)` や待ち受けで中断してください。`tokio::time::sleep` でワーカーのスレッドを止めてはいけません。
- `src/console/mod.rs` のスケジュールのコールバックは薄く保ちます。ジョブをディスパッチするかアクション関数を呼び出すようにし、中のロジックを `schedule:run` を実行せずに直接テストできるようにしてください。
- テストでは、`let queue = queue::fake();` でフェイクにしない限り、既定ですべてのジョブが `sync` 接続で実行されることに注意してください。

```rust
// src/jobs/process_podcast.rs
use laravel::queue::{Queueable, job};

use crate::models::Podcast;

#[derive(Queueable)]
pub struct ProcessPodcast {
    pub podcast_id: i64,
}

#[job]
impl ProcessPodcast {
    pub async fn handle(self) -> laravel::Result<()> {
        let podcast = Podcast::find_or_fail(self.podcast_id).await?;

        // ポッドキャストを処理する...
        let _ = podcast;

        Ok(())
    }
}
```
