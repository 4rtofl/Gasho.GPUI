# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = オーケストレーション

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = このセッションが司令塔になり、ほかのエージェントやモデルのセッションに作業を任せて、結果をまとめます。
orchestration-commander-model = 司令塔のモデル
# In the menu of a 「＋」, beside the item that starts a session.
orchestration-launch = オーケストレーションで起動…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

# { $limit }: usage-week-limit and the others like it, or orchestration-limit-of-model.
orchestration-limit = { $agent } の{ $limit }
orchestration-limit-of-account = { $agent }（{ $account }）の{ $limit }
# Of one model, or a group of them, alone.
orchestration-limit-of-model = { " " }{ $model } の上限
# { $limit }: one of the two above. What happened, first in the card.
orchestration-reached = { $limit }に達しました。
orchestration-used = { $limit }を { $percent }% 使いました。
orchestration-near = { $limit }が近づいています。
# The same, as why the work went to another model.
orchestration-as-reached = { $limit }に達したため
orchestration-as-used = { $limit }を { $percent }% 使っていたため
orchestration-as-near = { $limit }が近づいていたため
# Right after what happened. { $reset }: usage-reset-at or usage-reset-on.
orchestration-resets = { $reset }されます。
orchestration-reset-done = もうリセットされています。
# What comes of the session that is not handed over: alone, or in orchestration-not-switched.
orchestration-stays-once-usable = また使えるようになったら、この会話で続けられます
orchestration-stays-after-reset = リセットのあと、この会話で続けられます
orchestration-stays = この会話のまま続けられます
# 「切り替えない」 is the button beside it, orchestration-handoff-keep.
orchestration-not-switched = 「切り替えない」なら、{ $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = 司令塔の引き継ぎ
# 「引き継いで続行」 is its button, orchestration-handoff-go.
orchestration-handoff-about = 「引き継いで続行」を押すと、選んだモデルが新しい司令塔になり、工程の進み具合と、動いている作業を受け取って続けます。この会話は残ります。
orchestration-handoff-none = いま引き継げるモデルがありません。どれも、使えないか、利用枠が残り少なくなっています。この会話は残ります。
# Beside the first of the models.
orchestration-handoff-best = おすすめ
orchestration-handoff-keep = 切り替えない
orchestration-handoff-go = 引き継いで続行
orchestration-handoff-going = 引き継いでいます…
orchestration-handoff-failed = うまくいきませんでした。もう一度押してください。
# At the top of the screen, once the session was left. { $says }: what the Gasho server or gasho-daemon says.
orchestration-handoff-notice = 「{ $session }」の引き継ぎ：{ $says }
# Under the header of a session whose work went on with another model.
orchestration-rerouted = { $from } から { $to } に替えました

## The card that asks whether to trust the folder of a subtask (src/ui/composer/trust.rs)

orchestration-trust = フォルダーの信頼の確認
# { $name }: the subtask's. Its folder and clone-trust-warnings, with what Claude Code points out of it, are under this.
orchestration-trust-asks = このフォルダーを信頼して、「{ $name }」を始めますか？
orchestration-trust-about = 信頼すると、Claude Code はこのフォルダーのファイルを読み書きし、コマンドを実行できるようになります。フォルダーの中の設定やフック（hooks）が、確認なしで動くことがあります。信頼は Claude Code に保存され、次からは尋ねません。
# After 「信頼して始める」, asked again.
orchestration-trust-changed = Claude Code の注意書きが変わったので、まだ信頼していません。新しい注意書きを確かめて、もう一度答えてください。
# Beside its buttons, orchestration-trust-refuse and orchestration-trust-go.
orchestration-trust-refusing = 「信頼しない」なら、この作業を始めず、司令塔に伝えます
orchestration-trust-refuse = 信頼しない
orchestration-trust-go = 信頼して始める
orchestration-trust-going = 始めています…
# At the top of the screen, once the card is gone. { $says }: what the Gasho server or gasho-daemon says.
orchestration-trust-notice = 「{ $name }」のフォルダーの信頼：{ $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } が入っていません
orchestration-logged-out = { $agent } にログインしていません
orchestration-untold = { $agent } の状態を確かめられませんでした
orchestration-no-account = この API 接続がありません

## 設定 (src/ui/settings/orchestration.rs)

# Under 「オーケストレーション」 in the list of the settings. { $changed }: one of the two after it.
orchestration-value = 役割 { $count } 個・{ $changed }
orchestration-value-built-in = 組込のまま
orchestration-value-changed = 変更あり
orchestration-needs-update = 更新が要ります
orchestration-old-hub = この設定を保存できる版の Gasho サーバー（gasho-hub）が要ります。gasho-hub を更新すると、ここで変えられます。
orchestration-old-daemon = この設定に対応した gasho-daemon の working server がありません。gasho-daemon を更新すると、ここで変えられます。
orchestration-not-saved-yet = ここに出ているのは、まだ保存していない中身です。ほかの端末と gasho-daemon は、前の設定のままです。
orchestration-not-kept = 保存できませんでした：{ $why }
orchestration-discard = 変更を捨てる
orchestration-save-again = もう一度保存
orchestration-reset = 初期設定に戻す
orchestration-reset-ask = オーケストレーションの設定をすべて消して、組込の既定に戻しますか？ 足した役割と、書きかえた特徴も消えます。
orchestration-reset-confirm = 組込の既定に戻す

## Its orchestrator

orchestration-commander = 司令塔
orchestration-commander-about = 開始画面で「オーケストレーション」をオンにしたとき、最初に選ぶモデル
orchestration-commander-none = 決めない（開始画面で選ぶ）
orchestration-own-model = 既定のモデル
# A model with its agent, as a list of those of every agent has it.
orchestration-model-of = { $agent }・{ $model }
orchestration-model-of-api = { $agent }・{ $model }（API 接続）
# Whose model it is, beside its name.
orchestration-api-of = { $agent } の API 接続

## Its roles

orchestration-roles = 役割を受け持つモデル
orchestration-roles-about = 司令塔が任せる作業の役割です。上の候補から順に、最初に使えるモデルが受け持ちます。どの端末でも同じです。
orchestration-role = 役割
orchestration-role-model = 受け持つモデル
# Over the roles where the two are in one column.
orchestration-role-and-model = 役割と受け持つモデル
# Beside a role: one that is the person's own, or one built in that was changed.
orchestration-role-own = 独自
orchestration-role-changed = 変更あり
orchestration-role-no-model = いま使えるモデルがありません
# Beside the model that takes a role: how many more candidates it has.
orchestration-role-others = ほか { $count } 個
# Why a model was passed over. { $why }: one of the texts of 「Why a model cannot be used」.
orchestration-passed = { $model }：{ $why }
orchestration-unread = gasho-daemon は、最初に作業を任せるときに、{ $agent } のモデルの一覧を読みます
orchestration-unread-short = 使えるかは、まだ分かりません
orchestration-role-reset = この役割を組込に戻す
orchestration-role-delete = この役割を消す
orchestration-candidate-add = モデルを足す…
orchestration-candidate-remove = 候補から外す
orchestration-role-new = 役割を足す
orchestration-role-new-name = 役割の名前（例：翻訳）
orchestration-role-new-model = 受け持つモデル…
orchestration-role-new-add = 足す
orchestration-role-no-name = 役割の名前を入れてください。
orchestration-role-there = 「{ $name }」は、もうあります。
orchestration-role-pick-model = 受け持つモデルを選んでください。
orchestration-role-too-many = 変えた役割と足した役割は、合わせて { $max } 個までです。

## The Effort of a role

orchestration-effort-recommended = 推奨
# { $levels }: an Effort level, or orchestration-effort-range.
orchestration-effort-recommended-of = 推奨（{ $levels }）
# { $usual }, { $hard }: the levels for usual work and for hard work.
orchestration-effort-range = { $usual }〜{ $hard }
# Beside an Effort level that was set.
orchestration-effort-fixed = 固定
orchestration-effort-as-role = 役割と同じ
orchestration-effort-fixed-about = 司令塔がどう決めても、この段階で動かします。モデルに無いときは、近い段階にします。
orchestration-effort-about = 司令塔が、作業の難しさに合わせて決めます。
orchestration-effort-usual-about = 普段は { $usual } です。司令塔が作業に合わせて変えることもあります。
orchestration-effort-range-about = 普段は { $usual }、難しい作業は { $hard } です。司令塔が変えることもあります。

## What the models are good at

orchestration-models = モデルの特徴
orchestration-models-about = 司令塔が、作業を任せるモデルを選ぶときに読みます。どの端末でも同じです。
orchestration-models-others = その他のモデル（{ $count } 個）
orchestration-models-none = 特徴はまだ書かれていません
orchestration-tags = 得意なこと（、で区切ります）
orchestration-tags-example = 例：高速、調査
orchestration-tags-too-many = 得意なことは { $max } 個までです。
orchestration-tag-too-long = 得意なことは、1 つ { $max } 文字までです。
orchestration-note = メモ
orchestration-note-example = 例：Rust のレビューが得意
orchestration-model-reset = 組込に戻す
orchestration-model-clear = 特徴を消す

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = 利用枠が少ないとき
orchestration-limits-about = 上限で止まる前に、ほかのモデルに替える割合です。任せた作業は自動で替わり、司令塔は確かめてから替わります。どの端末でも同じです。
orchestration-limits-worker = 任せた作業
orchestration-limits-worker-about = この割合まで使うと、作業を自動で役割の次の候補に替えます
orchestration-limits-commander-about = この割合まで使うと、ほかのモデルに引き継ぐかを、会話の画面で確かめます
orchestration-limits-default = { $share }%（既定）
