<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：スウェーデン語

[用語集](../glossary.md)の語の、スウェーデン語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は du。ボタンとメニューは命令形（Kopiera・Skicka・Ta bort）。見出しは、文の始めの 1 字だけを大文字にする
- 引用符は ” ”（始めも終わりも ”）。三点リーダーは `…`。数の範囲は間を空けない `–`
- できなかったことは「Kunde inte …」、できないことは「Kan inte …」「Det går inte att …」。「it」にあたる代名詞は、指すものが決まらなければ省く（Kunde inte ladda.）
- 済んだことを知らせる文は「{ $name } har lagts till」のように har + 完了分詞（supinum）で書く。名前の性に左右されない。操作の記録（home-did-…）は過去形（Skickade・Nekade）で揃える
- 数の形は `[one]` と `*[other]`。verktygsanrop・fel・tecken・tillägg・steg のように単数と複数が同じ語は、分けずに 1 つだけ書く
- 固有名詞との複合語はハイフンでつなぐ（Gasho-servern・Codex-konto・Claude Code-session・API-nyckel）。gasho-daemon・gasho-hub は定冠詞の形にせず、要るときは「den här versionen av gasho-daemon」と書く
- worktree は共性名詞として扱う（en worktree・den här worktreen・worktrees）。Reaction は変化させず「denna Reaction」、複数は Reactions
- 時刻は「kl. { $time }」、「…前」は「för … sedan」、日付は「6 dec. 2026」、数字だけなら「6/12」「6/12 2026」。経過時間の単位は sek・min・tim
- 大きさの単位は kB・MB・GB（k は小文字）
- remove は ta bort、delete は radera。取り違えない

## 用語

| 英語 | スウェーデン語 | 注 |
| --- | --- | --- |
| working server | arbetsserver | en。arbetsservern・arbetsservrar。server だけにしない |
| Gasho server | Gasho-server | en。Gasho-servern |
| device | enhet | Gasho を開いている機械 |
| terminal | terminal | 文字の画面 |
| machine | maskin | 用語集に無い語。dator は手元の PC に読めるので使わない |
| register this device | registrera den här enheten | |
| registration code | registreringskod | |
| unregister | avregistrera | |
| update | uppdatera | 名詞は uppdatering |
| revert | återgå (till) | 版を戻すとき |
| offline | offline | |
| repository | repo | ett。repot・repon（複数）。GitHub を使う人の普段の言い方 |
| add a repository | lägga till ett repo | |
| remove | ta bort | 一覧から除く。ファイルは残る |
| delete | radera | 消える |
| worktree | worktree | en。worktreen・worktrees |
| branch | branch | en。branchen・brancher |
| commit | commit | en。複数は commits。uncommitted は ocommittad |
| clone, push | klona, pusha | |
| folder | mapp | |
| viewer | visare | |
| trust | lita på | trusted folder は betrodd mapp |
| heading | rubrik | |
| your own statuses | egna statusar | |
| location | plats | |
| session | session | en。sessionen・sessioner |
| start | starta | |
| reopen | öppna igen | |
| pause | pausa | |
| resume | återuppta | Resuming は Återupptas |
| fork | forka | 名詞は fork |
| conversation | konversation | |
| past conversations | tidigare konversationer | |
| chat | chatt | en。chatten・chattar |
| prompt | prompt | en。prompten・prompter |
| message | meddelande | |
| reply | svar | |
| turn | omgång | 指示と返答の 1 組。「Omgång { $turn }」 |
| message box | meddelandefält | |
| attachment | bilaga | |
| attach | bifoga | |
| schedule | schemalägga | |
| agent | agent | |
| subagent | subagent | |
| tool | verktyg | |
| tool call | verktygsanrop | 単数と複数が同じ |
| skill | färdighet | |
| message along the way | meddelande under arbetet | |
| steps | steg | |
| running in the background | körs i bakgrunden | |
| the official app | den officiella appen | |
| waiting for you | väntar på dig | 狭い所では Väntar |
| ready for input | redo för ny prompt | 文の中では redo för en ny prompt。väntar を使わない |
| working | arbetar | |
| idle | inaktiv | 用語集に無い語。無効（inaktiverad）と別 |
| done | klar | ärende・arbete・svar など中性の語では klart |
| unknown | okänd | |
| permission request | behörighetsbegäran | 複数は behörighetsbegäranden |
| allow | tillåta | |
| deny | neka | |
| question | fråga | |
| plan | plan | エージェントの計画だけ。料金プランは abonnemang |
| approve | godkänna | |
| view | visa | Senju で見るだけ |
| control | styra | Senju で操作する |
| interrupted | avbrutet | |
| account | konto | |
| log in | logga in | 名詞は inloggning |
| log out | logga ut | 名詞は utloggning |
| usage | användning | |
| limit | gräns | weekly limit は veckogräns、usage limit は användningsgräns |
| model | modell | |
| API connection | API-anslutning | |
| Home | Hem | |
| Settings | Inställningar | |
| Devices | Enheter | |
| Plugins | Tillägg | |
| sidebar | sidofält | |
| footer | sidfot | |
| tab | flik | |
| notification | notis | macOS と同じ |
| log | logg | |
| plugin | tillägg | ett。単数と複数が同じ |
| automation | automatisering | |
| draft | utkast | |
| paused | pausad | |
| install | installera | |
| remove（プラグイン） | ta bort | |
| enable | aktivera | |
| disable | inaktivera | |
| More tools | Fler verktyg | |
| default | standard | Reset to default は Återställ till standard。Effort の medium（標準）は Normal にして分ける |
| filter | filtrera | |
| sort | sortera | |
| reorder | ändra ordning | |
| pin | fästa | |
| unpin | lossa | |
| Cancel | Avbryt | やめる（Never mind）も同じ |
| Undo | Ångra | |
| Copy | Kopiera | |
| Send | Skicka | |
| orchestration | orkestrering | en。orkestreringen |
| orchestrator | orkestrerare | en。orkestreraren。単数と複数が同じ |
| role | roll | en。rollen・roller |
| candidate | kandidat | en。kandidaten・kandidater |
| hand over | lämna över | 名詞は överlämning。ボタンは Lämna över |
| built-in | inbyggd | 組込の既定は inbyggd standard |
