# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = toki musi sin
chat-today = tenpo suno ni
chat-yesterday = tenpo suno pini
chat-earlier = tenpo pini
chat-none = toki musi li lon ala.
# { $name }: a working server or an agent. { $problem }: a sentence.
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = mi ken ala kepeken e ilo Just Chat.
chat-connecting = mi awen linja tawa ilo lawa Gasho…
chat-missing = toki musi ni li lon ala. ken la ona li weka. ken la ilo pali ona li linja ala.

## The first screen of a new chat

# { $agent }: such as Claude or GPT.
chat-start-with = o open e toki musi tawa { $agent }
chat-starting = mi open…
# { $server }: a working server's name. A link follows on the line: chat-change-server.
chat-runs-on = ona li pali lon { $server } ·{ " " }
chat-change-server = o ante lon nasin ilo

## The chat open

chat-saving-name = mi awen e nimi…
chat-rename-tip = o ante e nimi
chat-delete-ends = tenpo pali ona li pini.
# { $server }: a working server's name.
chat-offline = { $server } li linja ala. ona li linja la sina ken awen toki.
chat-not-started = tenpo pali pi toki musi ni li open ala.
chat-start = o open
chat-not-reopened = mi ken ala open sin e toki musi ni.
chat-open-again = o open sin
chat-start-another = o open e toki musi sin
chat-waiting-session = mi awen e tenpo pali…
chat-reopening = mi open sin e toki…
# Tries again to keep the session with its chat in the list.
chat-keep-session = o awen e tenpo pali lon kulupu

## Why no chat can be started

# { $server }: a working server's name.
chat-server-outdated = ilo gasho-daemon lon { $server } li ken ala open e toki musi. o sin e ilo gasho-daemon.
chat-server-part-stopped = ilo Just Chat li pali ala lon { $server }.
# The button beside it, in the band over the page.
chat-open-plugins = o open e lipu pi ilo sin
chat-server-cannot = ilo pali ni li ken ala open e toki musi.
chat-no-server = ilo pali ala li ken open e toki musi. o sin e ilo gasho-daemon.
chat-daemon-cannot = ilo gasho-daemon ni li ken ala open e toki musi.
chat-part-stopped = wan daemon pi ilo Just Chat li pali ala.
# After an agent's name (chat-problem-of).
chat-agent-outdated = ilo gasho-daemon lon ilo pali ni li ken ala open e jan ilo ni.
chat-agent-not-installed = ilo pali ni li jo ala e ona.
chat-agent-logged-out = o kama insa.
chat-agent-cannot = ilo pali ni li ken ala open e ona.
chat-agent-no-chats = ilo gasho-daemon lon ilo pali ni li ken ala pali e toki musi pi jan ilo ni.

## What went wrong

chat-unknown-reason = mi sona ala e tan.
chat-no-session-id = ID pi tenpo pali li kama ala.
chat-session-missing = tenpo pali li kama pali, taso mi lukin ala e ona.
chat-session-ended = mi pini e tenpo pali pi toki musi.
chat-session-not-ended = mi ken ala pini e tenpo pali: { $error }
chat-session-not-kept = mi ken ala awen e tenpo pali lon kulupu pi toki musi: { $error }
chat-launched-not-kept = tenpo pali li open. taso mi ken ala awen e ona lon kulupu pi toki musi: { $error }
chat-resumed-not-kept = toki li kama pali. taso mi ken ala awen e ona lon kulupu pi toki musi: { $error }
# A setting of Just Chat. { $why } may be chat-value-not-saved.
chat-setting-not-kept = mi ken ala awen e ona: { $why }
chat-value-not-saved = mi ken ala awen e ijo ni.
chat-answer-unread = mi ken ala lukin e toki pi ilo Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = pali e toki musi
chat-log-attach = awen e tenpo pali pi toki musi
chat-log-rename = ante e nimi pi toki musi
chat-log-delete = weka e toki musi

## Just Chat's settings

chat-settings-server = ilo pali
chat-settings-server-note = toki musi sin li open lon ilo pali ni. toki musi pini li awen lon ilo pali ona.
# { $server }: a working server's name.
chat-settings-offline = { $server } (linja ala)
