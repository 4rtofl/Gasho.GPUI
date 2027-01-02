<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：ノルウェー語（ブークモール）

[用語集](../glossary.md)の語の、ノルウェー語（ブークモール）での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は du で呼ぶ。ボタンとメニューは命令形（Kopier、Slett、Legg til repo）、進行中は現在形（Lagrer …）、確かめる見出しは「Vil du slette …?」にする
- 引用符は « »。中に引用符が要るときも « » を使う。範囲は 1–5 と詰める
- 三点リーダーの前には U+00A0 を置く（Endre navn …）。パスの中（/home/rg/repos/…）には置かない
- 数の形は [one] と *[other]。単数と複数が同じ語（verktøykall、trinn、feil、tegn、min）は、分けずに 1 つだけ書く
- 複合語はつなげる（API-tilkobling のように略語が入るときと、Claude Code-økt のように名前が入るときは、ハイフンでつなぐ）
- 差し込みの名前には、語尾も冠詞も付けない。所有は「på { $server }」「i { $agent }」「til { $name }」と前置詞で書く
- 失敗は「Kunne ikke …」、できないことは「Kan ikke …」で始める
- 時刻の前には kl. を置く（kl. 9:05）。長さは記号で書く（40 sek、12 min、1 t 5 min）。文の中の「10 minutter」は語で書く
- 英語のまま使う語にも、ノルウェー語の語尾を付ける（worktreet、worktreer、prompter、pluginer、tokener、commiten、issuen、shellet）。skills と commits の複数だけは s のままにする。略語と製品の中の名前の語尾は、ハイフンの後に付ける（PR-en、URL-en、Reaction-en）
- 入力を求める文は「Skriv inn …」、一覧に「載っている」は「på listen」で揃える

## 用語

| 英語 | ノルウェー語（ブークモール） | 注 |
| --- | --- | --- |
| working server | arbeidsserver | 男性。複数は arbeidsservere。Gasho-server と必ず区別する |
| Gasho server | Gasho-server | 文の中では Gasho-serveren |
| device | enhet | 機械そのもの（machine）は maskin |
| terminal | terminal | |
| register this device | registrer denne enheten | |
| registration code | registreringskode | |
| unregister | avregistrer | ログアウト（logg ut）と区別する |
| update | oppdater | 名詞は oppdatering |
| revert | gå tilbake til | 番号の後に語が続くときは「versjon { $version } av …」 |
| offline | frakoblet | つながっているは tilkoblet |
| repository | repo | 中性。repoet、repoer、repoene |
| add a repository | legg til et repo | ボタンは Legg til repo |
| remove | fjern | slett と使い分ける |
| delete | slett | |
| worktree | worktree | 中性。worktreet、worktreer、worktreene |
| branch | gren | grenen、grener |
| folder | mappe | |
| viewer | visningsprogram | |
| trust | stole på | 命令形は Stol på |
| heading | overskrift | |
| your own statuses | egne statuser | 分け方の名前。文の中では «Egne statuser» |
| location | plassering | |
| session | økt | økten、økter、øktene |
| start | start | |
| reopen | åpne på nytt | |
| pause | sette på pause | |
| resume | gjenoppta | Resuming は Gjenopptar |
| fork | fork | 動詞は forke、名詞は forken |
| conversation | samtale | chat（Just Chat）と区別する |
| past conversations | tidligere samtaler | |
| chat | chat | chatten、chatter |
| prompt | prompt | 男性。prompten、prompter |
| message | melding | |
| reply | svar | |
| turn | runde | 「runde 3」と番号を後ろに置く |
| message box | meldingsfelt | meldingsfeltet |
| attachment | vedlegg | |
| attach | legg ved | |
| schedule | planlegg | |
| agent | agent | |
| subagent | subagent | |
| tool | verktøy | tool call は verktøykall |
| skill | skill | 複数は skills |
| message along the way | melding underveis | 複数は meldinger underveis |
| steps | trinn | 単数と複数が同じ |
| running in the background | kjører i bakgrunnen | |
| the official app | den offisielle appen | |
| waiting for you | venter på deg | 狭い所では Venter |
| ready for input | klar for ny prompt | 待機中（idle）は Ledig |
| working | jobber | 名詞の work は arbeidet |
| done | ferdig | GitHub の Issue の完了は Fullført |
| unknown | ukjent | |
| permission request | forespørsel om tillatelse | |
| allow | tillat | |
| deny | avslå | |
| question | spørsmål | |
| plan | plan | 料金のプランは abonnement |
| approve | godkjenn | |
| view | se | Senju。許可の名前と説明では名詞の visning（Tillat visning）。画面の表示の設定も Visning |
| control | styre | Senju。名詞は styring（Tillat styring）。画面を使わせることは skjermtilgang（Gi skjermtilgang） |
| interrupted | avbrutt | 動詞は avbryte。止める（stop）は stoppe |
| account | konto | kontoen、kontoer |
| log in | logg inn | 名詞は innlogging |
| log out | logg ut | |
| usage | bruk | |
| limit | grense | weekly limit は Ukentlig grense、usage limit は bruksgrense |
| model | modell | |
| API connection | API-tilkobling | |
| Home | Hjem | |
| Settings | Innstillinger | |
| Devices | Enheter | |
| Plugins | Pluginer | |
| sidebar | sidepanel | sidepanelet |
| footer | bunnlinje | |
| tab | fane | |
| notification | varsel | 複数は varsler |
| log | logg | |
| plugin | plugin | 男性。pluginen、pluginer |
| automation | automatisering | |
| draft | utkast | |
| paused | på pause | |
| install | installer | |
| enable | aktiver | |
| disable | deaktiver | |
| More tools | Flere verktøy | |
| default | standard | Make default は Gjør til standard、Reset to default は Tilbakestill til standard |
| filter | filtrer | |
| sort | sorter | |
| reorder | endre rekkefølge | |
| pin | fest | |
| unpin | løsne | |
| Cancel | Avbryt | 送るのを取り消すときは Avbryt sending |
| Undo | Angre | |
| Copy | Kopier | |
| Send | Send | |
| orchestration | orkestrering | orkestreringen |
| orchestrator | orkestrator | 男性。orkestratoren |
| role | rolle | rollen、roller |
| candidate | kandidat | 男性。kandidaten、kandidater |
| hand over | overføre | 名詞は overføring。ボタンは Overfør。overlevere は命令形が「生き残る」と同じ形になるので使わない |
| built-in | innebygd | 組込の既定は innebygd standard |
