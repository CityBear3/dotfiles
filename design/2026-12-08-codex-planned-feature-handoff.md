# [Design Doc] Codex の設計・計画セッションから Feature Lead への引き継ぎ

2026-12-08 · 承認済み

## Context and scope

**新しい planned work では、エンジニアと Astra が実装計画まで作り、承認と実行開始の許可が揃った時点で Sol に引き継ぐ。** 現行の `agentic-engineering-workflow` は、設計を始めたセッションが実行調整も担う。Factory 導入までの間、この二つの仕事を既存のスキルで分担する。

### Goals

- Sol が承認済み Plan から着手可能な Task を選び、統合検証と Feature 全体の受入まで調整できる。
- エンジニアは普段の Herdr で Sol と対話できる。Task Lead の起動は画面のフォーカスやワークスペース一覧に影響しない。
- 実装中に設計判断が必要になれば、根拠と問いを Astra に戻し、決定後に影響する作業を再開できる。

### Non-goals

- lightweight の作業は開始セッションで完結する。承認済みの既存 Plan は承認時の workflow に従う。
- Factory の実装と、計画専用の第3の Agent の導入。

## Overview

エンジニアは GPT-6.2 Astra（`xhigh`）と計画を作る。実行中の窓口は、普段使う Herdr の Feature Lead（GPT-6.2 Sol）である。各 Task Lead は別の名前付き Herdr セッションで動き、担当 worktree の唯一の書き手として実装・検証・修正を行う。[既存の Task Lead 実行ループ](../docs/design/2026-09-05-codex-task-lead-execution-loop.md#planned-task-lead-responsibilities)

```text
Engineer + Astra
    |
    | approved Plan + authorization to start
    v
Feature Lead (Sol)                    Task Lead
Engineer's Herdr session              Named Herdr session / Task worktree
    |------------ ready Task ------------>|
    |<--------- result + evidence --------|
```

## Detailed design

設計から実行へ移るとき、両立させたいことが二つある。

- エンジニアは、実装を進めるうちに新しい設計判断が必要になっても、それまでの経緯を踏まえて議論を続けられる。
- 実行担当は、何を満たせば完了か、どの Task から着手できるかを把握し、日々の進行をエンジニアに委ねずに済む。

一つのセッションで最後まで進めれば、設計の経緯は自然に引き継がれる。ただし、そのセッションが並行する Task の起動や監視も担うことになる。では、Feature Contract が固まった時点で実行担当へ渡すのはどうか。たとえば二つの Task に分けようとして、共有 API の後方互換性をどちらが保証するかが初めて問題になることがある。この時点では、作業の分け方を決めるために、まだ設計対話が必要になる。

そこで、Astra とエンジニアが Task 分割・依存順・検証条件まで詰める。Implementation Plan が承認され、その版の実行開始が許可されたところで、Sol の Feature Lead に渡す。Sol は Plan を根拠に後続 Task を開始でき、そこに根拠がない設計判断は、実装で得た証拠とともに元の対話へ戻せる。

### Sol が最初の Task を起動する条件

| 引き継ぐもの | 照合する内容 |
| --- | --- |
| 調整用ワークスペース | 対象 Feature の文書と作業場所が一致するか |
| Design Doc・Feature Contract・Implementation Plan | 承認された版か。Task の責務、依存先、検証条件はどこに定められているか |
| 承認と実行許可の根拠 | エンジニアがこの版を承認し、その実行開始を許可したか。[現行の実行開始条件](../codex/skills/execute-plan/SKILL.md#validate-plan-entry) |

### Task が質問したときの宛先

全 Task をエンジニアの Herdr に置けば状態を一覧できるが、並行する Task の数だけ画面の項目が増える。そこで Task を別の名前付きセッションに置き、監視と質問の取り次ぎを Sol に任せる。Agent 名やペイン ID はサーバーごとの識別子なので、Sol は Task ごとに **セッション名と、その中の Agent 名またはペイン ID** を組で記録する。[Herdr の名前付きセッション](https://herdr.dev/tui/docs/persistence-remote/#named-sessions)

1. **検知する。** Task 側を `--session` で指定し、`agent wait` で `blocked` を検知する。
2. **質問を読む。** `agent read` で該当 Task の画面を読み、エンジニアの判断が必要な問いを Feature 側に提示する。
3. **回答を返す。** Codex の選択式ダイアログなら、同じ宛先に `agent send-keys` で選択と確定を送る。[Task の監視と再開手順](../codex/skills/dispatch-task-leads/SKILL.md#observe-without-proxying-the-local-loop)

### 設計を差し戻した Task の再開条件

承認済み Plan の依存順で解決できる場合は、Sol が先行 Task の受入を確認して後続を開始する。設計変更が必要なら、Sol は影響する Task、実装で判明した事実、決めるべき点をエンジニアと Astra に渡す。判断と必要な再承認を受けた後、改訂版でも有効な Task 結果を照合してから後続を開始する。

## Cross-cutting concerns

### 実機で確認できた範囲

2026-12-08 に Herdr 0.9.5 で確認した。質問の往復には、一時 Git worktree の Codex CLI 0.174.0（GPT-6.2 Sol、Plan モード）を使った。

| 確認した性質 | 観測結果 |
| --- | --- |
| 表示の分離 | 両サーバーとも TUI 未接続のまま Task ペインのコマンドが完了。各一覧には自分の検証用ワークスペースだけが現れた。 |
| 質問の検知 | Codex が `request_user_input` を呼び出すと、Feature 側の `agent wait --until blocked` が成功。`agent read` で二択を読めた。 |
| 同じ Task の再開 | `agent send-keys` で2番目の `Indigo` を選ぶと、同じスレッドが `RECEIVED Indigo` と応答。質問と回答のツール呼び出し ID も一致した。 |

### Feature 全体で残る二つの問い

- **中断からの復帰** — どの情報を使って、実行中だった Sol Feature Lead を特定するか。
- **設計への差し戻し** — Sol から元の Astra セッションへ問いを届け、再承認された Plan を Sol に返す経路をどうするか。

次の検証では、一件の Plan を開始し、設計変更を経て再開する。再承認された版に基づいて、一つの Feature Lead だけが対象 Task を再開することを確かめる。

## Alternatives considered

| 計画を誰が作るか | 利点 | 引き受ける負担 |
| --- | --- | --- |
| **Astra（採用）** | Task 分割で見つかった設計上の問いを元の対話で解決できる。 | 別の担当者が Contract だけで計画を作れるかは確かめにくい。 |
| Sol | Feature Contract 承認直後に渡し、別の担当者が計画を作れるかを毎回試せる。 | Sol が Task 分割と実行調整を兼ねる。 |
| 計画専用の第3の Agent | 計画工程の入出力を独立に確かめられる。 | Feature ごとに引き継ぎが一回増える。 |

採用案でも、`create-plan` の入力は承認済み Feature Contract、出力は Implementation Plan である。この境界を維持すれば、後から計画の担当を替えられる。
