# プロジェクト独自のルール

## コミットメッセージ
コミットは基本的にユーザーが行う。もし頼まれたら以下を確認。
commitlint の標準設定（`@commitlint/config-conventional`）に合わせる。
メッセージ文字数は80文字まで。
例：
```
feat(tasks): add description field
fix: format .claude/settings.json
docs: add frontend test command to AGENTS.md
revert: restore English AGENTS.md and agent skills
```
