<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：チェコ語

[用語集](../glossary.md)の語の、チェコ語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者には vykání（vy、小文字）で話す。ボタン・メニューは動詞の不定形（Kopírovat・Smazat）、手順の説明は命令形（Zadejte název.）、押すと何が起きるかの説明は三人称（Spustí novou relaci…）にする
- 文の始めだけを大文字にする。ボタンと見出しに句点は付けない
- 引用符は „ “。数と単位の記号（s・min・h・MB・KB・%・px）の間は U+00A0。小数は「,」
- 数の形は [one]（1）・[few]（2–4）・*[other]（0 と 5 以上）の 3 つ。主語になる数では動詞も変わる（1 relace čeká・2 relace čekají・5 relací čeká）。前置詞も変わる（v 1・ve 2・v 5）
- 「〜できませんでした」は、目的語があれば「Nepodařilo se …」「… se nepodařilo …」、無ければ名詞で「Spuštění se nezdařilo」。「〜できません」は Nelze …
- 進行中は再帰動詞と … にする（Ukládá se…・Načítají se dovednosti…）。したことの記録は受け身の分詞にする（Odeslán prompt・Smazáno）
- 差し込みの名前は格で形を変えられないので、前に名詞を置く（na pracovním serveru { $server }・zařízení { $device }・agent { $agent }）か、「Odebráno: { $name }」のようにコロンの後ろに置く。名前を主語にした過去形は性が決まらないので使わない（{ $agent } má hotový plán）
- 時刻の前に v を置かない（ve 14:00 と形が変わるため）。「Načteno: { $time }」「v čase { $time }」「od … do …」にする
- 曜日の短い形 po（月曜）は前置詞の po（〜のあと）と同じ綴りなので、文の中ではかっこに入れる（Týdně (po, st)・21. pro (po) 9:05）
- 利用者の性が分かる言い方（jste zamítl）を避ける
- gasho-daemon・gasho-hub・Claude Code・Codex は男性。gasho-daemon・gasho-hub・Claude・Gasho・Effort は変化させず、Codex・GitHub・Chrome は変化させる（v Codexu・na GitHubu）

## 用語

| 英語 | チェコ語 | 注 |
| --- | --- | --- |
| working server | pracovní server | server だけにしない。Reactions のカードとダイアログの見出しは、幅が足りないので Běží na |
| Gasho server | server Gasho | gasho-hub を名前で言う所は server gasho-hub |
| device | zařízení | |
| this device | toto zařízení | |
| terminal | terminál | |
| register this device | zaregistrovat toto zařízení | API 接続を登録するときも zaregistrovat。リポジトリは přidat |
| registration code | registrační kód | |
| unregister | zrušit registraci | |
| update | aktualizovat、名詞は aktualizace | |
| revert | vrátit (na verzi …) | |
| offline | offline | |
| repository | repozitář | |
| add a repository | přidat repozitář | |
| remove | odebrat | 一覧から除く。smazat と分ける |
| delete | smazat | |
| worktree | worktree | 男性、変化させない（tento worktree・5 worktree） |
| branch | větev | |
| folder | složka | |
| viewer | prohlížeč souborů | |
| trust | důvěřovat | 信頼しているフォルダーは důvěryhodná složka |
| heading | sekce | worktree を分ける見出し。文章の見出しは nadpis |
| your own statuses | vlastní stavy | 分け方の名前は „Vlastní stavy“ |
| location | umístění | |
| session | relace | 女性 |
| start | spustit | |
| reopen | znovu otevřít | |
| pause | pozastavit | |
| resume | obnovit | 再開中は Obnovuje se |
| fork | fork | 男性。動詞は vytvořit fork |
| conversation | konverzace | |
| past conversations | minulé konverzace | |
| chat | chat | Just Chat の会話。konverzace と分ける |
| prompt | prompt | 男性 |
| message | zpráva | |
| reply | odpověď | |
| turn | kolo | 番号は後ろに置く（kolo 5） |
| message box | pole pro zprávu | |
| attachment | příloha | |
| attach | přiložit | |
| schedule | naplánovat | |
| agent | agent | 男性・活動体（pl. agenti） |
| subagent | subagent | 男性・活動体（pl. subagenti） |
| tool | nástroj | |
| tool call | volání nástroje | |
| skill | dovednost | |
| message along the way | průběžná zpráva | |
| steps | kroky | |
| running in the background | běží na pozadí | バックグラウンドのタスクは úloha na pozadí |
| the official app | oficiální aplikace | |
| waiting for you | čeká na vás | 狭い所では Čeká |
| ready for input | připraveno na prompt | 文の中では připravená na další prompt。čeká を使わない |
| working | pracuje | |
| idle | nečinné | |
| done | hotovo | |
| unknown | neznámé | |
| permission request | žádost o povolení | プラグインなどの権限（permission）は oprávnění |
| allow | povolit | |
| deny | zamítnout | |
| question | otázka | |
| plan | plán | Claude.ai などの契約のプランも plán |
| approve | schválit | |
| view | sledovat | Senju。macOS の画面共有と同じ語 |
| control | ovládat | Senju |
| interrupted | přerušeno | |
| interrupt | přerušit | |
| account | účet | |
| log in | přihlásit (se) | ボタンは Přihlásit se。名詞は přihlášení |
| log out | odhlásit (se) | 名詞は odhlášení |
| usage | využití | |
| limit | limit | |
| weekly limit | týdenní limit | 上限が始め直すのは obnovení |
| model | model | |
| API connection | připojení k API | |
| Home | Domů | 文の中では obrazovka Domů |
| Settings | Nastavení | |
| Devices | Zařízení | 文の中では obrazovka Zařízení |
| Plugins | Pluginy | |
| sidebar | boční panel | |
| footer | zápatí | |
| tab | karta | セッションの header は záhlaví |
| notification | oznámení | 「この端末に通知する」は upozorňovat |
| log | log | |
| plugin | plugin | 男性 |
| automation | automatizace | |
| draft | koncept | Reactions |
| paused | pozastavené | |
| install | nainstalovat | |
| enable | zapnout | povolit（許可）と分ける |
| disable | vypnout | |
| More tools | Další nástroje | |
| default | výchozí | |
| Reset to default | Obnovit výchozí | |
| filter | filtrovat | |
| sort | řadit、名詞は řazení | |
| reorder | změnit pořadí | |
| pin | připnout | |
| unpin | odepnout | |
| Cancel | Zrušit | 「やめる」（Never mind）も同じ |
| Undo | Vrátit zpět | |
| Copy | Kopírovat | 押したあとは Zkopírováno |
| Send | Odeslat | |
| Reaction, Reactions | Reaction, Reactions | 訳さない。女性（nová Reaction） |
| uncommitted change | změna bez commitu | |
| unpushed commit | neodeslaný commit | |
| orchestration | orchestrace | |
| orchestrator | orchestrátor | 男性。4 格は活動体の形 orchestrátora |
| role | role | 女性。1 role・2 role・5 rolí |
| candidate | kandidát | 男性・活動体（pl. kandidáti）。候補から外すのは odebrat z kandidátů |
| hand over | předat (orchestraci) | 見出しは Předání orchestrace、進行中は Předává se… |
| built-in | vestavěný | 「組込の既定」は vestavěné nastavení |
