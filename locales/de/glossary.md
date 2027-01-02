<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：ドイツ語

[用語集](../glossary.md)の語の、ドイツ語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は Sie で呼ぶ。ただし、なるべく人を出さない。頼む文は「Bitte gasho-daemon aktualisieren.」のように Bitte と不定形で短く書き、手順が続くときだけ Sie の命令形にする
- ボタン・メニュー・手順の見出しは不定形（Kopieren、Konto hinzufügen）。進行中は「Wird gespeichert …」の形
- 引用符は „ “。間を空けない区切りの線は –、文の途中の線は前後に空白を置いた –。範囲は 1–5 と詰める
- 三点リーダーの前には U+00A0 を置く（Umbenennen …）
- 数の形は [one] と *[other]。3 格で形が変わる語（vor 2 Tagen）は、差し込みの側でなく、文の側で形を選ぶ
- 差し込みの名前には冠詞も格の語尾も付けない。「Entfernt: { $name }.」のように、名前を言い切りの後か 1 格・4 格の場所に置き、どんな値でも正しい文にする。`time-days` などの長さ（2 Tage）は、seit・nach の後に置かない
- 製品名と名詞をハイフンでつながない（Claude Code-Sitzung とせず、Sitzung mit Claude Code。Plugin { $name }）。ドイツ語の中で固まっているもの（Gasho-Server、API-Verbindung、Tool-Aufruf）はつなぐ
- 失敗は「… konnte nicht … werden.」か「… fehlgeschlagen.」、できないことは「… kann nicht … werden.」
- 時間の長さは記号で書く（40 s、12 min、1 h 5 min）。文の中の「10 Minuten」は語で書く

## 用語

| 英語 | ドイツ語 | 注 |
| --- | --- | --- |
| working server | Arbeitsserver | 男性。複数も同じ形。Gasho-Server と必ず区別する |
| Gasho server | Gasho-Server | |
| device | Gerät | 機械そのもの（machine）は Rechner |
| terminal | Terminal | |
| register this device | dieses Gerät registrieren | |
| registration code | Registrierungscode | |
| unregister | Registrierung aufheben | ログアウト（abmelden）と区別する |
| update | aktualisieren | 名詞は Update |
| revert | auf … zurücksetzen | |
| offline | offline | |
| repository | Repository | 中性。複数は Repositorys |
| add a repository | Repository hinzufügen | 狭いメニューの「追加・解除」は Repositorys verwalten |
| remove | entfernen | löschen と使い分ける |
| delete | löschen | |
| worktree | Worktree | 男性。複数は Worktrees |
| branch | Branch | 男性。複数は Branches |
| folder | Ordner | |
| viewer | Viewer | |
| trust | vertrauen | 3 格を取る（dem Ordner vertrauen） |
| heading | Überschrift | |
| your own statuses | Eigene Status | 分け方の名前。文の中では „Eigene Status“ |
| location | Speicherort | |
| session | Sitzung | |
| start | starten | |
| reopen | wieder öffnen | |
| pause | pausieren | |
| resume | fortsetzen | Resuming は Wird fortgesetzt |
| fork | forken | 名詞は Fork |
| conversation | Unterhaltung | Chat（Just Chat）と区別する |
| past conversations | frühere Unterhaltungen | |
| chat | Chat | |
| prompt | Prompt | 男性。複数は Prompts |
| message | Nachricht | |
| reply | Antwort | |
| turn | Runde | 「Runde 3」と番号を後ろに置く |
| message box | Eingabefeld | |
| attachment | Anhang | 複数は Anhänge |
| attach | anhängen | |
| schedule | planen | |
| agent | Agent | 弱変化（den Agenten） |
| subagent | Subagent | 弱変化 |
| tool | Tool | tool call は Tool-Aufruf |
| skill | Skill | |
| message along the way | Zwischennachricht | |
| steps | Schritte | |
| running in the background | Läuft im Hintergrund | |
| the official app | die offizielle App | |
| waiting for you | Wartet auf Sie | 狭い所では Wartet |
| ready for input | Eingabebereit | 文の中では小文字の eingabebereit（wenn die Sitzung eingabebereit ist）。待機中（idle）は Bereit |
| working | Arbeitet | |
| done | Fertig | GitHub の Issue の完了は Erledigt |
| unknown | Unbekannt | |
| permission request | Berechtigungsanfrage | |
| allow | erlauben | |
| deny | ablehnen | |
| question | Frage | |
| plan | Plan | 料金のプランは Abo |
| approve | genehmigen | |
| view | ansehen | Senju。画面の表示の設定は Ansicht |
| control | steuern | Senju |
| interrupted | Unterbrochen | 動詞は unterbrechen。止める（stop）は stoppen |
| account | Konto | 複数は Konten |
| log in | anmelden | 名詞は Anmeldung |
| log out | abmelden | |
| usage | Nutzung | |
| limit | Limit | weekly limit は Wochenlimit |
| model | Modell | |
| API connection | API-Verbindung | |
| Home | Startseite | |
| Settings | Einstellungen | |
| Devices | Geräte | |
| Plugins | Plugins | |
| sidebar | Seitenleiste | |
| footer | Fußzeile | |
| tab | Tab | 男性 |
| notification | Benachrichtigung | |
| log | Protokoll | |
| plugin | Plugin | 中性 |
| automation | Automatisierung | |
| draft | Entwurf | |
| paused | Pausiert | |
| install | installieren | |
| enable | aktivieren | |
| disable | deaktivieren | |
| More tools | Weitere Tools | |
| default | Standard | Make default は Als Standard、Reset to default は Auf Standard zurücksetzen |
| filter | filtern | |
| sort | sortieren | |
| reorder | neu anordnen | |
| pin | anheften | |
| unpin | lösen | |
| Cancel | Abbrechen | |
| Undo | Rückgängig | |
| Copy | Kopieren | |
| Send | Senden | |
| orchestration | Orchestrierung | 女性。起動の項目は Mit Orchestrierung starten |
| orchestrator | Orchestrator | 男性。セッションやモデルを指す。引き継ぎの見出しは Übergabe der Orchestrierung |
| role | Rolle | |
| candidate | Kandidat | 弱変化（den Kandidaten） |
| hand over | übergeben | 名詞は Übergabe。作業を任せるのは delegieren（delegierte Arbeit） |
| built-in | integriert | 組込の既定は integrierter Standard。組込に戻すボタンは Auf Standard zurücksetzen |
