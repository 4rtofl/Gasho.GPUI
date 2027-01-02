<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：オランダ語

[用語集](../glossary.md)の語の、オランダ語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は je / jouw（強めるときだけ jou）で呼びます。u は使いません
- ボタンとメニューは不定形で書きます（Opslaan、Naam wijzigen、Sessie starten）。文の中の頼みは命令形です（Werk gasho-daemon bij.）
- 進行中は、ボタンと同じ不定形に … を付けます（Opslaan…）。文にするときは「wordt / worden …」で書きます
- 失敗は、目的語があれば「Kon … niet …」、無ければ「… is niet gelukt」です。理由が「:」で続くときは「… mislukt: { $error }」。今できないことは「Kan … niet …」です
- 引用符は “ ”、アポストロフィーは ’ です。複数形の ’s は、repository’s・pagina’s のように綴りで要る語だけに付けます
- 数の形は [one] と *[other]。uur は複数でも形が変わらないので、分けません
- 複合語はつなげ、固有名詞・略語・英語の 2 語の名前とはハイフンでつなぎます（werkserver、toolaanroep、shellopdracht、Gasho-server、API-verbinding、Claude Code-sessie）。差し込みとはハイフンでつながず、前置詞か名詞を前に置きます（sessies van { $agent }）
- 数の範囲は 1–60、時刻の前は om、日付の前は op です。% の前に空白は入れません
- delete と repository の remove を取り違えないように、delete は verwijderen、一覧から除くだけの remove は weghalen / uit … halen にします
- 「Add or remove repositories」は、幅が狭いので、どこでも Repository’s beheren と書きます
- GitHub のコメントは opmerking、Reactions の 1 回の実行は run（複数は runs）です

## 用語

| 英語 | オランダ語 | 注 |
| --- | --- | --- |
| working server | werkserver | 複数は werkservers。server だけにしない |
| Gasho server | Gasho-server | |
| device | apparaat | 複数は apparaten。「この端末」は dit apparaat |
| terminal | terminal | 文字の画面 |
| register this device | dit apparaat registreren | |
| registration code | registratiecode | |
| unregister | registratie intrekken | uitloggen（ログアウト）と分ける |
| update | bijwerken | 名詞は update |
| revert | terugzetten | 「terugzetten naar { $version }」 |
| offline | offline | |
| repository | repository | de。複数は repository’s |
| add a repository | een repository toevoegen | |
| remove（リポジトリ・サイドバー） | weghalen, uit … halen | 一覧から除くだけ。フォルダーは残る |
| delete | verwijderen | フォルダーやデータが消える |
| worktree | worktree | de。複数は worktrees |
| branch | branch | de。複数は branches |
| folder | map | 複数は mappen |
| viewer | viewer | |
| trust | vertrouwen | |
| heading | kop | 複数は koppen |
| your own statuses | eigen statussen | |
| location | locatie | clone を入れるフォルダー |
| clone | klonen | 過去分詞は gekloond |
| session | sessie | 複数は sessies |
| start | starten | |
| reopen | heropenen | |
| pause | pauzeren | 状態は gepauzeerd |
| resume | hervatten | |
| fork | forken | 名詞は fork |
| conversation | gesprek | 複数は gesprekken |
| past conversations | eerdere gesprekken | |
| chat | chat | 複数は chats。会話（gesprek）と分ける |
| prompt | prompt | 複数は prompts |
| message | bericht | 複数は berichten |
| reply | antwoord | reactie は Reactions と紛れるので使わない |
| turn | beurt | 複数は beurten。番号は「beurt { $turn }」 |
| message box | berichtveld | |
| attachment | bijlage | 複数は bijlagen |
| attach | bijvoegen | |
| schedule | inplannen | 計画（plan）と分ける |
| agent | agent | 複数は agents |
| subagent | subagent | 複数は subagents |
| tool | tool | 「ツールの呼び出し」は toolaanroep（複数は toolaanroepen） |
| skill | skill | 複数は skills |
| message along the way | tussentijds bericht | 複数は tussentijdse berichten |
| steps | stappen | |
| running in the background | actief op de achtergrond | |
| the official app | de officiële app | |
| waiting for you | wacht op jou | 答えるのを待っている |
| ready for input | klaar voor invoer | wacht を使わず、waiting for you と分ける |
| working | bezig | |
| done | voltooid | klaar だけにしない（klaar voor invoer と紛れる） |
| idle | inactief | |
| unknown | onbekend | |
| permission request | toestemmingsverzoek | 許しは toestemming。プラグインの permissions は rechten |
| allow | toestaan | |
| deny | weigeren | |
| question | vraag | 複数は vragen |
| plan | plan | |
| approve | goedkeuren | |
| view | bekijken | |
| control | bedienen | 名詞は bediening |
| interrupted | onderbroken | |
| account | account | het。複数は accounts |
| log in | inloggen | 名詞は login。複合語は inlog- にする（inlogpagina、inlogknop） |
| log out | uitloggen | 名詞は logout |
| usage | gebruik | |
| limit | limiet | de。複合語は weeklimiet、5-uurslimiet、gebruikslimiet |
| model | model | 複数は modellen |
| API connection | API-verbinding | |
| Home | Home | |
| Settings | Instellingen | |
| Devices | Apparaten | |
| Plugins | Plug-ins | |
| sidebar | zijbalk | |
| footer | voettekst | |
| tab | tabblad | 複数は tabbladen |
| notification | melding | 複数は meldingen |
| log | logboek | |
| plugin | plug-in | 複数は plug-ins |
| automation | automatisering | 複数は automatiseringen |
| draft | concept | |
| paused | gepauzeerd | |
| install | installeren | |
| remove（プラグイン・アカウント） | verwijderen | 入れたものを外す・登録したものを消す |
| enable | inschakelen | 状態は ingeschakeld |
| disable | uitschakelen | 状態は uitgeschakeld |
| More tools | Meer tools | |
| default | standaard | 「標準に戻す」は Standaard herstellen |
| filter | filteren | |
| sort | sorteren | |
| reorder | volgorde wijzigen | |
| pin | vastzetten | |
| unpin | losmaken | |
| Cancel | Annuleren | 「やめる」（Never mind）は Toch niet |
| Undo | Ongedaan maken | |
| Copy | Kopiëren | |
| Send | Versturen | |
| orchestration | orkestratie | de。起動の項目は Starten met orkestratie |
| orchestrator | orkestrator | de。セッションやモデルを指す。引き継ぎの見出しは Overdracht van de orkestratie |
| role | rol | de。複数は rollen |
| candidate | kandidaat | de。複数は kandidaten |
| hand over | overdragen | 名詞は overdracht。作業を任せるのは delegeren（gedelegeerd werk） |
| built-in | ingebouwd | 組込の既定は ingebouwde standaard。組込に戻すボタンは Standaard herstellen |
