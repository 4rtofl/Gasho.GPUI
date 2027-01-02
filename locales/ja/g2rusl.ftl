# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The cards of a reply (g2rusl)

## Around a card (src/ui/g2rusl.rs)

g2rusl-show-words = 文で見る
g2rusl-hide-words = 文を閉じる
# G2RUSL is the language a card is written in.
g2rusl-copy = G2RUSL をコピー
# { $why }: one of the last texts of this file.
g2rusl-stopped = この値では続けられません。{ $why }

## The parts of a card (src/ui/g2rusl/parts.rs, controls.rs, picture.rs)

# Beside the label of a control, while its value is one the agent guessed.
g2rusl-guess = 仮の値
# Under a list or a chart: how many more there are than are shown.
g2rusl-omitted = ほかに { $count } 件
# The last of a card's options, to write an answer not among them; the next one is in its empty field.
g2rusl-other = その他
g2rusl-other-answer = 自分の言葉で書く
# A value that is true or false, on the axis of a chart.
g2rusl-yes = はい
g2rusl-no = いいえ

## The buttons that send a message from a card (src/ui/g2rusl/send.rs, pull.rs)

# Over the button: what is sent when it is pressed.
g2rusl-send-text = 送る文：{ $text }
# On a track whose handle is pulled to its end to send. { $label }: what that does, as the agent wrote it, such as Start.
g2rusl-pull = 引いて、{ $label }
g2rusl-sent = 送りました
# Under the button: why the message was not sent.
g2rusl-not-connected = 接続していないため、送れませんでした。
g2rusl-maybe-sent = 届いたかどうか分かりません。会話に出ていなければ、もう一度送ってください。
# The next three: a message Claude Code or another agent would not take as words.
g2rusl-refused-shell = 「!」で始まる文は、シェルのコマンドとして実行されるので、カードからは送れません。
g2rusl-refused-command = 「/」で始まる文は、エージェントのコマンドとして実行されるので、カードからは送れません。
# Files, and the other things an agent reads by “@”.
g2rusl-refused-file = 「@」で始まる名前のファイルなどを、エージェントが読み込むので、カードからは送れません。

## A pull request a card shows the state of (src/ui/g2rusl/live.rs)

# The working server's gasho-daemon is too old.
g2rusl-pr-not-here = PR の今の状態は、この working server では読めません。
g2rusl-pr-not-connected = 接続していないため、PR の今の状態を読めません。
g2rusl-pr-missing = PR が見つかりません。
# { $why }: a sentence, such as that gh isn’t logged in.
g2rusl-pr-unread = PR の今の状態を読めません。{ $why }
g2rusl-pr-failed = PR の今の状態を読めませんでした。1 分後にもう一度読みます。

## A sound of a card that is not heard (src/ui/g2rusl/sound.rs)

# Under its button. { $why }: a sentence, the next text or one of viewer-sound-… (viewer.ftl), such as that there is no
# device.
g2rusl-unheard = 鳴らせませんでした。{ $why }
# The audio output device: opened, it takes nothing. The Viewer says it too ({ $why } of viewer-sound-not-played and
# viewer-video-silent).
g2rusl-sound-no-answer = 音を出す機器が応えません。

## Why a card cannot go on with a value, after g2rusl-stopped (src/ui/g2rusl/says.rs)

# The names in the texts, such as range( ), are of the language the card is written in.
g2rusl-stop-steps = 計算が多すぎます（{ $most } 歩まで）。
g2rusl-stop-calls = 式が込み入りすぎています。
g2rusl-stop-range = range( ) で作れるのは { $most } 個までです。
g2rusl-stop-scan = { ".scan( )" } でくり返せるのは { $most } 回までです。
g2rusl-stop-unit = 単位が長すぎます（{ $most } 字まで）。
g2rusl-stop-nesting = 値の入れ子が深すぎます（{ $most } 段まで）。
g2rusl-stop-text = 画面に出す文字が多すぎます（合わせて { $most } KB まで）。
g2rusl-stop-parts = 部品が多すぎます（{ $most } 個まで）。
# A part: a slider, a text, a button and so on. The card has functions that make them.
g2rusl-stop-part-calls = 部品を返す関数を使いすぎています（{ $most } 回まで）。
g2rusl-stop-sends = 会話に送るボタンは { $most } つまでです。
g2rusl-stop-bounds = 範囲が大きすぎます（-{ $most }〜{ $most } まで）。
# { $name }: the value, as it is named in the card.
g2rusl-stop-shared-input = 「{ $name }」に 2 つの部品がつながっています。
g2rusl-stop-shapes = 絵の形が多すぎます（{ $most } 個まで）。
g2rusl-stop-sound = 音が長すぎます（{ $notes } 音、{ $seconds } 秒まで）。
