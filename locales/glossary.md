<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集

画面の文を訳すときに、同じ語をいつも同じ訳にするための表です。訳し方は、スキル [translate-texts](../.agents/skills/translate-texts/SKILL.md) にあります。日本語と英語のほかの言語の訳と、その言語の決まり（引用符・話し方など）は、`locales/<言語>/glossary.md` にあります。語を足すときは、どの言語の用語集にも足します。

## 訳さずに書くもの

Gasho・Gasho Canary・Senju・Just Chat・Reactions（1 つは Reaction）・Claude Code・Claude・Codex・Antigravity・Qwen Code・GitHub・Git・gasho-daemon・gasho-hub・Effort・Markdown・PR・モデルの名前・コマンド・ファイルの名前・キーの名前

## 機械とつなぎ方

| 日本語 | 英語 | 何を指すか |
| --- | --- | --- |
| working server | working server | gasho-daemon が動き、エージェントを動かす機械。server だけにすると、Gasho サーバーと区別が付かない |
| Gasho サーバー | Gasho server | gasho-hub が動く機械。端末と working server がつながる |
| 端末（Gasho を使う機械） | device | Gasho を開いているパソコンやスマートフォン。「この端末」は this device |
| 端末・ターミナル（文字の画面） | terminal | コマンドを打つ画面。「端末で claude を起動して」の「端末」はこちら |
| 端末を登録する | register this device | Gasho サーバーに、端末を使えるようにする |
| 登録コード | registration code | 端末や working server を登録するときに入れるコード |
| 登録を取り消す（端末） | unregister | その端末や working server を、使えないようにする |
| 更新する・戻す（版） | update, revert | |
| オフライン | offline | 機械がつながっていない |

## リポジトリ

| 日本語 | 英語 | 何を指すか |
| --- | --- | --- |
| リポジトリ | repository | |
| リポジトリを追加・登録する | add a repository | サイドバーに出るようにする |
| 登録を外す | remove | 一覧から除く。フォルダーは残る |
| 削除する | delete | フォルダーやデータが消える。remove と使い分ける |
| worktree | worktree | Git の worktree。訳さず、複数は worktrees |
| ブランチ | branch | |
| フォルダー | folder | |
| 信頼する | trust | Claude Code が、フォルダーの中で動くことを許す |
| 見出し（サイドバー） | heading | worktree を分けて並べる名前 |
| 手で決めた状態 | your own statuses | 見出しごとに worktree を分ける、分け方の 1 つ |
| 置き場所（clone） | location | clone を入れるフォルダー |

## セッションと会話

| 日本語 | 英語 | 何を指すか |
| --- | --- | --- |
| セッション | session | gasho-daemon が起動し、画面から見て操作できる、エージェント 1 つ分 |
| 起動する | start | セッションを始める |
| 開き直す | reopen | 終わった会話を、新しいセッションで続ける |
| 休止・再開 | pause, resume | 「再開中」は Resuming |
| フォーク | fork | 会話を途中から分ける |
| 会話 | conversation | |
| 過去の会話 | past conversations | |
| チャット | chat | Just Chat の会話 |
| 指示 | prompt | 使う人がエージェントに送る文 |
| 発言 | message | 会話の中の 1 つの文。だれのものでも使う |
| 返答 | reply | エージェントの答え |
| やりとり | turn | 1 つの指示と、その返答までのひとまとまり |
| 入力欄 | message box | |
| 添付 | attachment, attach | |
| 予約（メッセージ） | schedule | 時刻を決めて送る |
| エージェント | agent | |
| サブエージェント | subagent | |
| ツール | tool | 「ツールの呼び出し」は tool call |
| スキル | skill | |
| 途中の発言 | message along the way | 作業の途中で、エージェントが書いた文 |
| 作業の工程 | steps | |
| バックグラウンドで実行中 | running in the background | |
| 公式アプリ | the official app | Claude のアプリ |

## 確認と状態

| 日本語 | 英語 | 何を指すか |
| --- | --- | --- |
| 確認待ち | waiting for you | 権限の確認・質問・計画の承認に、使う人が答えるのを待っている。狭い所では Waiting |
| 入力待ち | ready for input | 作業が終わり、次の指示を待っている。確認待ちと違う語にする |
| 作業中 | working | |
| 完了 | done | |
| 不明 | unknown | |
| 権限の確認 | permission request | |
| 許可・拒否 | allow, deny | |
| 質問 | question | |
| 計画・承認 | plan, approve | |
| 見る・操作する（Senju） | view, control | 画面を見るだけか、押す・打つまでするか |
| 中断 | interrupted | 使う人が作業や返答を止めた |

## アカウントと使用量

| 日本語 | 英語 | 何を指すか |
| --- | --- | --- |
| アカウント | account | |
| ログイン・ログアウト | log in, log out | 名詞は login, logout |
| 使用量 | usage | |
| 上限 | limit | 「週の上限」は weekly limit |
| モデル | model | |
| API 接続 | API connection | URL とキーで登録する、モデルのつなぎ先 |

## 画面

| 日本語 | 英語 | 何を指すか |
| --- | --- | --- |
| ホーム・設定・端末・プラグイン | Home, Settings, Devices, Plugins | サイドバーの項目 |
| サイドバー・フッター・タブ | sidebar, footer, tab | |
| ビューアー | viewer | ファイルや画像を、窓いっぱいに開いて見る画面 |
| 通知 | notification | |
| プラグイン | plugin | |
| 自動処理 | automation | Reactions の前の名前 |
| 作りかけ・停止中（Reactions） | draft, paused | |
| 入れる・外す（プラグイン） | install, remove | |
| 有効・無効 | enable, disable | |
| その他のツール | More tools | サイドバーから隠した項目が入る |
| 既定 | default | 「標準に戻す」は Reset to default |
| 絞り込む・並べ替える | filter, sort | 手でドラッグして並べ替えるのは reorder |
| 固定する・固定を解除 | pin, unpin | |
| キャンセル・元に戻す・コピー・送信 | Cancel, Undo, Copy, Send | |

## オーケストレーション

| 日本語 | 英語 | 何を指すか |
| --- | --- | --- |
| オーケストレーション | orchestration | 1 つのセッションが、ほかのエージェントやモデルのセッションに作業を任せて、結果をまとめる機能 |
| 司令塔 | orchestrator | 作業を任せて、結果をまとめるセッション |
| 役割 | role | 任せる作業の種類。役割ごとに、受け持つモデルを決める |
| 候補 | candidate | 役割を受け持てるモデル。上から順に、最初に使えるものが受け持つ |
| 引き継ぐ | hand over | 司令塔の会話の続きを、別のモデルに任せる |
| 組込 | built-in | アプリに初めから入っている設定 |
