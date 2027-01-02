<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：デンマーク語

[用語集](../glossary.md)の語の、デンマーク語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は du で呼ぶ。De や man は使わない。確認の問いは「Vil du …?」、失敗は「Kunne ikke …」、今できないことは「Kan ikke …」で始める
- ボタンとメニューは命令形（Send, Slet, Gem）。アクセントは、ほかの語と同じ形になる動詞だけに付ける（Kopiér, Aktivér, Gruppér, Markér, Kassér）。ほかは付けない（Annuller, Opdater, Installer, Registrer, Rediger, Deaktiver）
- 引用符は “ ”、アポストロフィーは ’。固有名の属格は s を付けるだけにする（Claude Codes）。{ $agent } などの差し込みには属格の s を付けず、「på」「fra」「for」で言い換える
- 複合語はつなげて書く（beskedfelt, forbrugsgrænse）。固有名・略語・差し込みとの複合語はハイフンでつなぐ（Gasho-server, API-nøgle, Claude Code-session, { $agent }-session）
- 従属節の前にコンマを置く（Vælg, hvad du vil bruge）。命令文どうしを og でつなぐときも置く（Åbn siden, og log ind）。短いボタンでは置かない（Stop og skift）
- 数の形は [one]（1 のとき）と *[other]。trin・svar・værktøjskald・fejl・tegn のように単複が同じ語は、分けずに 1 つだけ書く
- 日付は「6. dec. 2026」、時刻の前は「kl. 9:05」（「siden kl. 9:05」「modtaget kl. 9:05」）。経過は「for 5 min. siden」、あとは「om 5 minutter」。範囲は – でつなぎ、空白を入れない（1–60）
- 差し込みが名前のときは、性で形が変わる語を前後に置かない。要るときは名詞を前に置く（branch { $branch }, runde { $turn }）
- 操作の記録（home-did-*・turns-answer-*）は、主語を書かずに過去形にする（Slettede et worktree）
- 画面の場所を言うときは「under Enheder」「under Konti」のように、サイドバーの項目の名前で言う

## 用語

| 英語 | デンマーク語 | 注 |
| --- | --- | --- |
| working server | arbejdsserver | en。複数は arbejdsservere。Gasho サーバーと区別するため、server だけにしない |
| Gasho server | Gasho-server | en。文の中では Gasho-serveren |
| device | enhed | en。複数は enheder |
| this device | denne enhed | |
| terminal | terminal | en。device の enhed と使い分ける |
| register this device | registrer denne enhed | |
| registration code | registreringskode | en |
| unregister | afregistrer | |
| update | opdater | 名詞は opdatering |
| revert | rul tilbage | 前の版に戻すこと。画面を戻る Tilbage と区別する |
| offline | offline | |
| repository | repository | et。repositoryet・複数は repositories。複数の定形は使わず、「dine repositories」「alle repositories」のように言う |
| add a repository | tilføj et repository | |
| remove | fjern | 一覧から除く。ファイルは残る |
| delete | slet | フォルダーやデータが消える |
| worktree | worktree | et。複数は worktrees。定形は作らず、「dette worktree」のように言う |
| branch | branch | en。branchen・複数は branches |
| folder | mappe | en |
| viewer | fremviser | |
| trust | stole på | 命令形は stol på。「信頼しているフォルダー」は betroet mappe |
| heading | overskrift | en。複数は overskrifter |
| your own statuses | Dine egne statusser | |
| location | placering | en |
| session | session | en。複数は sessioner |
| start | start | |
| reopen | genåbn | |
| pause | sæt på pause | 状態は På pause |
| resume | genoptag | 「再開中」は Genoptager |
| fork | fork | en。動詞は forke（過去形は forkede） |
| conversation | samtale | en |
| past conversations | tidligere samtaler | |
| chat | chat | en。複数は chats。Just Chat の会話だけに使う |
| prompt | prompt | en。複数は prompts |
| message | besked | en。複数は beskeder |
| reply | svar | et。複数も svar |
| turn | runde | en。複数は runder。「3 件目」は runde 3 |
| message box | beskedfelt | et |
| attachment | vedhæftet fil | |
| attach | vedhæft | |
| schedule | planlæg | |
| agent | agent | en |
| subagent | subagent | en |
| tool | værktøj | et。複数は værktøjer |
| tool call | værktøjskald | et。複数も同じ形 |
| skill | skill | en。複数は skills |
| message along the way | besked undervejs | |
| steps | trin | et。複数も同じ形 |
| running in the background | kører i baggrunden | |
| the official app | den officielle app | |
| waiting for you | venter på dig | 狭い所では Venter |
| ready for input | klar til input | |
| working | arbejder | |
| done | færdig | |
| unknown | ukendt | |
| permission request | anmodning om tilladelse | 狭い所では Kræver tilladelse |
| allow | tillad | |
| deny | afvis | |
| question | spørgsmål | et |
| plan | plan | en。料金のプランは abonnement にする |
| approve | godkend | |
| view | se | Senju で、画面を見るだけのこと。名詞は visning |
| control | styr | Senju で、画面を操作すること。名詞は styring |
| interrupted | afbrudt | 動詞は afbryd。接続が切れたことも「Forbindelsen blev afbrudt」と言う |
| account | konto | en。複数は konti |
| log in | log ind | 名詞は login |
| log out | log ud | 名詞は logout |
| usage | forbrug | et |
| limit | grænse | en。使用量の上限は forbrugsgrænse、週の上限は ugegrænse |
| model | model | en |
| API connection | API-forbindelse | en |
| Home | Hjem | |
| Settings | Indstillinger | |
| Devices | Enheder | |
| Plugins | Plugins | |
| sidebar | sidepanel | et |
| footer | footer | en |
| tab | fane | en |
| notification | notifikation | en。message の besked と使い分ける |
| log | log | |
| plugin | plugin | et。pluginet・複数は plugins |
| automation | automatisering | en |
| draft | kladde | en |
| paused | på pause | |
| install | installer | |
| enable | aktivér | |
| disable | deaktiver | |
| More tools | Flere værktøjer | |
| default | standard | 複合語にする（standardmodel, standardkonto）。Effort の「標準」は Normal |
| Reset to default | Nulstil til standard | |
| filter | filtrer | |
| sort | sortering | 「並べ替え：…」は「Sortering: …」 |
| reorder | ændre rækkefølgen | |
| pin | fastgør | |
| unpin | frigør | |
| Cancel | Annuller | 「やめる」（Never mind）は Lad være |
| Undo | Fortryd | |
| Copy | Kopiér | |
| Send | Send | |
| orchestration | orkestrering | en。起動の項目は Start med orkestrering |
| orchestrator | orkestrator | en。定形は orkestratoren。引き継ぎの見出しは Overdragelse af orkestreringen |
| role | rolle | en。複数は roller |
| candidate | kandidat | en。複数は kandidater |
| hand over | overdrag | 名詞は overdragelse。作業を任せるのは uddeleger（uddelegeret arbejde） |
| built-in | indbygget | 組込の既定は indbygget standard。組込に戻すボタンは Nulstil til standard |
