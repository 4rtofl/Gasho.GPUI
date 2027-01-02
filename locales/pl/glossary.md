<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：ポーランド語

[用語集](../glossary.md)の語の、ポーランド語での訳です。語の意味は、そちらにあります。

## 決まり

- ボタンとメニューは、2 人称単数の命令形で書く（Zapisz、Usuń、Zaktualizuj）。コピーだけは、macOS・Windows と同じ Kopiuj にする
- Pan・Pani は使わない。利用者を指す代名詞は大文字で始める（Ciebie、Twój）。利用者の性が出る過去形（zrobiłeś など）は書かず、「Usunięto …」「Nie udało się …」の人を出さない形にする
- 引用符は „ ”。画面やボタンの名前を文の中で書くときに使う。画面の中の名前（アカウント・worktree・セッション）も、文の中では „ ” で囲む
- 数の形は [one]・[few]・[many]・*[other] の 4 つを書き、[many] と *[other] は同じ文にする。文字列で入る差し込みには「Tokeny: { $total }」のように、数で形が変わらない言い方を使う
- 差し込みは格変化しないので、前に名詞を置く（Sesja { $session }、konto „{ $name }”）か、「na { $server }」のように格が目立たない言い方にする
- 進行中は動作の名詞に … を付ける（Zapisywanie…、Uruchamianie…）。失敗は「Nie udało się …」、できないことは「Nie można …」
- セッションの状態は現在形（Pracuje、Czeka、Czeka na Ciebie）。サイドバーの見出しとホームの数のように、いくつもまとめるときは複数形（Pracują、Czekają na Ciebie、Bezczynne）
- worktree・Reaction・Effort・Gasho・Claude Code などの訳さない語は、格変化させない。worktree は男性名詞（ten worktree、5 worktree）、Reaction は女性名詞（ta Reaction）、複数は Reactions として扱う
- 「一覧から除く」と「消す」は、どちらも usunąć になる。除くほうには必ず場所を付ける（Usuń z listy、Usuń z paska bocznego）。Usuń だけなら、消えることを指す
- かかった時間は「1 h 30 min」「5 s」のように、格変化しない記号で書く

## 用語

| 英語 | ポーランド語 | 注 |
| --- | --- | --- |
| working server | serwer roboczy | 複数は serwery robocze。serwer だけにしない |
| Gasho server | serwer Gasho | |
| device | urządzenie | |
| this device | to urządzenie | |
| terminal | terminal | |
| register this device | zarejestruj to urządzenie | |
| registration code | kod rejestracyjny | |
| unregister | wyrejestruj | |
| update | aktualizacja, zaktualizuj | |
| revert | przywróć | 版を戻す |
| offline | offline | |
| repository | repozytorium | |
| add a repository | dodaj repozytorium | 追加と除くを合わせた画面は Zarządzaj repozytoriami |
| remove | usuń z listy | 場所を必ず付ける。プラグインは odinstaluj |
| delete | usuń | |
| worktree | worktree | 格変化させない。男性名詞 |
| branch | gałąź | |
| folder | folder | |
| viewer | przeglądarka plików | |
| trust | zaufaj, ufać | „zaufany folder” |
| heading | nagłówek | |
| your own statuses | własne statusy | |
| location | lokalizacja | |
| session | sesja | |
| start | uruchom | |
| reopen | otwórz ponownie | |
| pause | wstrzymaj | |
| resume | wznów | |
| fork | fork, utwórz fork | |
| conversation | rozmowa | |
| past conversations | poprzednie rozmowy | |
| chat | czat | Just Chat の会話だけ |
| prompt | prompt | promptu、prompty、promptów と変化する。polecenie はコマンドのこと |
| message | wiadomość | |
| reply | odpowiedź | |
| turn | tura | |
| message box | pole wiadomości | |
| attachment | załącznik | |
| attach | dołącz | |
| schedule | zaplanuj | |
| agent | agent | |
| subagent | subagent | |
| tool | narzędzie | |
| tool call | wywołanie narzędzia | |
| skill | umiejętność | |
| message along the way | wiadomość pośrednia | |
| steps | kroki | |
| running in the background | działa w tle | |
| the official app | oficjalna aplikacja | |
| waiting for you | czeka na Ciebie | 狭い所では Czeka。まとめるときは Czekają na Ciebie |
| ready for input | gotowa na prompt | セッションに合わせた女性形。種類の名前は Gotowość na prompt |
| working | pracuje | まとめるときは Pracują |
| done | ukończono | 終了したセッションは zakończona で、別の語にする |
| unknown | nieznane | |
| permission request | prośba o zgodę | プラグインの権限は uprawnienia |
| allow | zezwól | |
| deny | odmów | |
| question | pytanie | |
| plan | plan | |
| approve | zatwierdź | |
| view | podgląd | |
| control | sterowanie | |
| interrupted | przerwano | |
| account | konto | |
| log in | zaloguj się | 名詞は logowanie |
| log out | wyloguj się | ボタンとメニューは、幅が無いので Wyloguj |
| usage | użycie | |
| limit | limit | weekly limit は limit tygodniowy |
| model | model | |
| API connection | połączenie API | |
| Home | Strona główna | |
| Settings | Ustawienia | |
| Devices | Urządzenia | |
| Plugins | Wtyczki | |
| sidebar | pasek boczny | |
| footer | stopka | |
| tab | karta | カードは kafelek にして、karta と分ける |
| notification | powiadomienie | |
| log | dziennik | |
| plugin | wtyczka | |
| automation | automatyzacja | |
| draft | szkic | |
| paused | wstrzymana | まとまりの見出しは Wstrzymane |
| install | zainstaluj | |
| enable | włącz | |
| disable | wyłącz | |
| More tools | Więcej narzędzi | |
| default | domyślne, domyślny | |
| filter | filtruj | |
| sort | sortuj | |
| reorder | zmień kolejność | |
| pin | przypnij | |
| unpin | odepnij | |
| Cancel | Anuluj | |
| Undo | Cofnij | |
| Copy | Kopiuj | |
| Send | Wyślij | |
| orchestration | orkiestracja | |
| orchestrator | orkiestrator | |
| role | rola | 1 rola・2 role・5 ról |
| candidate | kandydat | 候補から外すのは usuń z kandydatów |
| hand over | przekaż (orkiestrację) | 見出しは Przekazanie orkiestracji、進行中は Przekazywanie… |
| built-in | wbudowany | 「組込の既定」は wbudowane ustawienia |
