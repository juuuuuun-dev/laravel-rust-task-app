---
name: inertia-frontend
description: Laravel for Rust アプリケーションで、Inertia v3、React、TypeScript、Tailwind を使ったフロントエンドのページやフォームを作る。resources/js/、resources/css/、resources/views/ 配下のファイルを作成・編集するとき、または Inertia のレスポンスや共有 props をつなぐときに使う。
---

# Inertia フロントエンド（React + TypeScript + Vite Plus）

Laravel for Rust のサーバー側の Inertia 連携（描画、遅延／ライブ props、フラッシュデータ、エラーページ、SSR、テスト）については、`<docs>/inertia.md`（`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で場所を確認）を参照してください。クライアント側の Inertia v3 の API（`@inertiajs/react`、`<Form>`、`useForm`、永続レイアウト、手動の画面遷移、スクロールの管理）については、公式の Inertia ドキュメント https://inertiajs.com/docs/v3 も参照できます。ただし、そこにあるサーバー側の例は Laravel PHP で書かれているので、Rust の API は必ずインストール済みの `<docs>/inertia.md` で確認してください。

## 構成

- `resources/js/app.tsx` — Inertia のクライアント側のエントリーポイント。
- `resources/js/pages/` — ページコンポーネント。`inertia::render("Posts/Index", ...)` は `resources/js/pages/Posts/Index.tsx` に対応します。
- `resources/js/pages/Error.tsx` — 独自の Inertia エラーページ。
- `resources/views/app.html` — ルートの HTML テンプレート。
- `resources/css/app.css` — Tailwind CSS v4 のエントリーポイント。
- `src/http/middleware/handle_inertia_requests.rs` — 共有 props、ルートのビュー、エラーページ、アセットのバージョン管理。

再利用するコンポーネントは `resources/js/components/`、レイアウトは `resources/js/layouts/`、共有の型は `resources/js/types/` に置きます。1つのページでしか使わない型はそのページのファイルに書いてください。

## バックエンドからフロントエンドへの規約

- ページは `web` ルートから `inertia::render("Resource/Page", props! { ... })` で描画します。Inertia のルートでは `HandleInertiaRequests` が実行される必要があります（`src/app.rs` の `web` ミドルウェアグループに登録済み）。
- props にはページに必要なものだけを渡します。パスワードのハッシュやトークンのような機密の列を、シリアライズされる props にまるごと入れないでください。
- 認証済みユーザーの概要やアプリ名のような共有 props には `HandleInertiaRequests::share` を使います。
- フォーム送信後の一度きりのメッセージは、リダイレクトを返す前に `inertia::flash` を呼びます。メッセージは `usePage().flash` から読み、表示する前に型を確かめてください（例：`typeof toast === 'string'`）。
- スターターの `props.status` は、Inertia のミドルウェアが実行される前に `Redirect::with` で設定した通知など、セッションのフラッシュから来ます。このパターンについては、インストール済みドキュメントの `inertia.md#expired-pages` を参照してください。
- `POST`／`PUT`／`PATCH`／`DELETE` のハンドラの後は `redirect!(...)` か `Redirect::to(...)` を返し、Inertia がきれいにリダイレクトを追えるようにします。バリデーションエラーは、エラーをフォームに付けた状態で自動的に元のページへリダイレクトされます。

## React、Inertia v3、Tailwind v4 の規約

- すべてのページコンポーネントの props には、Rust の `props! { ... }` の内容に合わせて明示的に型を付けます。
- アプリ内のリンクには、画面遷移がクライアント側で完結するよう、必ず Inertia の `<Link>` コンポーネントを使います（`<a>` タグは使わない）。
- フォームの送信には `@inertiajs/react` の Inertia の `<Form>` コンポーネントを優先して使います（CSRF、バリデーションエラー、`processing`、リセットをきれいに扱ってくれます）。`useForm` はプログラムから細かく制御したい場合だけ使い、Inertia を通さずに素の `<form>` 要素を送信しないでください。
- 遅延 props を描画するときは、最初の `undefined` の状態を必ずローディングやスケルトンの表示で扱ってください。
- Tailwind CSS v4 のテーマトークンは `resources/css/app.css` で `@import "tailwindcss";` と `@theme` を使って設定します（`tailwind.config.js` は作らない）。v3 の非推奨のユーティリティ（`bg-opacity-*` → `bg-blue-500/50`、`flex-shrink-*` → `shrink-*`、`flex-grow-*` → `grow-*`）は避け、兄弟要素の間隔にはマージンより `gap-*` を優先し、アプリがダークモードに対応している場合は既存の `dark:` バリアントに合わせてください。
- SSR が有効な場合は、サーバーとクライアントの最初の描画を同じにしてください。タイムスタンプ、ロケール、ランダムな値は Rust の props から渡すか、ブラウザでしか使えない状態は `useEffect` の中で初期化します。
- フロントエンドの変更が反映されない場合や、Vite のマニフェストのエラーが出た場合は、`npm run build` を実行してください（または `npm run dev` が動いていることを確認する）。

## 確認用のコマンド

```sh
npm run types:check   # TypeScript の型チェック（tsc --noEmit）
npm run check         # Vite Plus のリント／フォーマットのチェック
npm run test          # フロントエンドのテスト（監視モードは npm run test:watch）
npm run build         # 本番用のフロントエンドのビルド
npm run build:ssr     # 本番用のクライアント + SSR のビルド
```
