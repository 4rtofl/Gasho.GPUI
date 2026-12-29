# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The HTML an agent puts in its reply: its card in the conversation, and the panel beside the conversation with its
### pages.

## The card (src/ui/reply_html/card.rs)

# { $name }: the page, as the agent's call names it.
html-being-made-named = HTML を用意しています…（{ $name }）
html-being-made = HTML を用意しています…
# In the card's place while its pages are in the panel beside the conversation.
html-beside = 横のパネルで開いています
html-open-beside = 横のパネルで開く
# Takes the pages back from the panel into the card.
html-put-back = ここに戻す
# Between light and dark, of the page alone.
html-turn-theme = ページの明暗を変える
# Shows all of a tall page.
html-show-rest = 続きを見る
# Shows the start of a tall page alone again.
html-fold = たたむ
html-show-source = ソースを見る
html-hide-source = ソースを閉じる
html-source-loading = 読み込んでいます…
html-copy = HTML をコピー

## What a page was kept from

# On the line that opens the list of the addresses.
html-blocked = 外への通信を { $count } 件止めました
html-blocked-many = 外への通信を { $count } 件以上止めました
html-blocked-note = 返答の中のページは、外と通信できません。
# Under the addresses, how many more there are.
html-blocked-more = ほかに { $count } 件

## Why there is no page

# { $path }: the file or the folder the HTML came from.
html-not-opened = HTML を開けませんでした（{ $path }）
html-page-not-opened = ページを開けませんでした（{ $path }）
html-open-again = もう一度開く
# { $server }: a working server.
html-offline = { $server } はオフラインです。つながると、ここに出ます。
# { $error }: why, a sentence.
html-source-not-read = ソースを読めませんでした。{ $error }
