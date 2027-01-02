<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：ハンガリー語

[用語集](../glossary.md)の語の、ハンガリー語での訳です。語の意味は、そちらにあります。

## 決まり

- 話し方：人を出さない書き方（Nem sikerült menteni.）を基本にし、利用者に頼むときと聞くときは、丁寧な 3 人称にする（Válasszon…、Törli ezt a worktree-t?）。te は使わない。例外は、利用者がエージェントに送る指示の見本だけ（Derítsd ki…）
- ボタン・メニュー・見出しは名詞の形にする（Másolás、Küldés、Törlés）。進行中は同じ語に … を付け（Mentés…）、済んだことは -va/-ve にする（Mentve、Törölve）
- 失敗は「Nem sikerült ＋ 不定詞」、できないことは「Nem lehet …」か「nem …-ható」にする
- 引用符は „ ”。範囲は –（空白なし）。小数点は「,」、% は数に付けて書く
- 数の後ろの名詞は単数形のままなので、ほとんどの文は形を分けない。動詞や代名詞が変わるときだけ [one] と *[other] に分ける
- 差し込みには語尾を付けず、前に a/az も置かない。「itt: { $server }」「erre: { $version }」「ezzel: { $agent }」のように、指す語とコロンの後ろに置くか、「{ $name } bővítmény」のように後ろに名詞を置く。番号は「{ $turn }. forduló」と書く
- Gasho は、語尾が付くと Gashó- になる（Gashóban、Gashóból、Gashót）。複合語ではハイフンでつなぐ（Gasho-szerver）。黙字で終わる名前にはハイフンを付ける（Claude-nak、Claude Code-ból）。Codex と GitHub には、そのまま付ける（Codexben、GitHubon）
- worktree は訳さず、語尾をハイフンで付ける（worktree-k、worktree-ben、worktree-címsor）
- 「itt: { $server }」は、itt のすぐ後ろにコロンを置けるときだけ使う。working server の gasho-daemon の不具合を伝える文は「{ $server }: a gasho-daemon …」と、名前を先に置く
- 決まった版の番号は語尾を付けて書く（legalább a 0.10.0-s verzióra、régebbi a 0.10.0-s verziónál）
- Claude（エージェント）には冠詞を付けず、Claude Code（道具）とモデルの名前には付ける（a Claude Code、a Haiku、a Fable）。Effort の段階は Effort-szint

## 用語

| 英語 | ハンガリー語 | 注 |
| --- | --- | --- |
| working server | munkaszerver | Gasho-szerver と区別する |
| Gasho server | Gasho-szerver | |
| device | eszköz | 「この端末」は ez az eszköz |
| terminal | terminál | |
| register this device | az eszköz regisztrálása | |
| registration code | regisztrációs kód | |
| unregister | regisztráció visszavonása | |
| update | frissítés | |
| revert | visszaállítás | |
| offline | offline | |
| repository | adattár | |
| add a repository | adattár hozzáadása | |
| remove | eltávolítás | törlés（delete）と使い分ける |
| delete | törlés | |
| worktree | worktree | 複数は worktree-k |
| branch | ág | |
| folder | mappa | |
| viewer | megjelenítő | |
| trust | megbízik benne、megbízhatónak jelöl | 信頼したフォルダーは megbízható mappa |
| heading | címsor | セッションのヘッダー（fejléc）と使い分ける |
| your own statuses | saját állapotok | |
| location | hely | |
| session | munkamenet | |
| start | indítás | |
| reopen | újranyitás | 文の中の動詞は nyissa meg újra |
| pause | szüneteltetés | 休止中は szünetel |
| resume | folytatás | 再開中は folytatódik |
| fork | elágaztatás | できたものは elágazás |
| conversation | beszélgetés | |
| past conversations | korábbi beszélgetések | |
| chat | csevegés | Just Chat の会話だけに使う |
| prompt | utasítás | |
| message | üzenet | |
| reply | válasz | |
| turn | forduló | 番号は 5. forduló |
| message box | üzenetmező | |
| attachment | melléklet | |
| attach | csatolás | |
| schedule | ütemezés | |
| agent | ügynök | |
| subagent | alügynök | |
| tool | eszköz | device と同じ語なので、eszközhívás・képernyőeszközök のような複合語だけで使う |
| tool call | eszközhívás | |
| skill | készség | |
| message along the way | köztes üzenet | |
| steps | lépések | |
| running in the background | fut a háttérben | |
| the official app | a hivatalos alkalmazás | |
| waiting for you | Önre vár | 狭い所でも同じ |
| Waiting | Önre vár | 数だけのときは { $count } vár |
| ready for input | utasításra kész | Önre vár と Kész の両方と区別する |
| working | dolgozik | |
| done | kész | |
| unknown | ismeretlen | |
| permission request | engedélykérés | |
| allow | engedélyezés | プラグインの enable には使わない |
| deny | elutasítás | |
| question | kérdés | |
| plan | terv | |
| approve | jóváhagyás | |
| view | megtekintés | |
| control | vezérlés | |
| interrupted | megszakítva | |
| account | fiók | |
| log in | bejelentkezés | |
| log out | kijelentkezés | |
| login | bejelentkezés | |
| logout | kijelentkezés | |
| usage | használat | |
| limit | korlát | |
| weekly limit | heti korlát | |
| model | modell | |
| API connection | API-kapcsolat | |
| Home | Kezdőlap | |
| Settings | Beállítások | |
| Devices | Eszközök | |
| Plugins | Bővítmények | |
| sidebar | oldalsáv | |
| footer | állapotsor | |
| tab | lap | 画面・ページは képernyő・oldal |
| notification | értesítés | |
| log | napló | |
| plugin | bővítmény | |
| automation | automatizálás | |
| draft | piszkozat | |
| paused | szünetel | |
| install | telepítés | |
| enable | bekapcsolás | allow（engedélyezés）と使い分ける |
| disable | kikapcsolás | |
| More tools | További funkciók | eszköz にすると Eszközök（Devices）の続きに見えるので、funkció にする。入力欄の ツール（Ultracode・Fast）も Funkciók |
| default | alapértelmezett | 狭い札とボタンだけ Alap |
| Reset to default | Alapértelmezés visszaállítása | |
| filter | szűrés | |
| sort | rendezés | |
| reorder | átrendezés | |
| pin | rögzítés | |
| unpin | rögzítés feloldása | |
| Cancel | Mégse | 送る前の指示・予約の取り消しは Visszavonás |
| Undo | Visszavonás | |
| Copy | Másolás | |
| Send | Küldés | |
| clone | klónozás | |
| commit | commit | |
| push | push | 動詞は pusholt |
| review（PR） | véleményezés | |
| Reaction、Reactions | Reaction、Reactions | 訳さない。語尾はそのまま付ける（Reactionként） |
| trigger | kiváltó esemény | 自動処理を動かすきっかけ |
| condition | feltétel | |
| run（自動処理） | futás | |
| plan（契約） | csomag | 計画（terv）と区別する |
| catalog | katalógus | |
| orchestration | orkesztráció | vezénylés は軍の指揮も指すので使わない |
| orchestrator | orkesztrátor | |
| role | szerepkör | |
| candidate | jelölt | |
| hand over | átadás | 受け取るほうは átvesz |
| built-in | beépített | 組込の既定は beépített alapértékek |
