<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：イタリア語

[用語集](../glossary.md)の語の、イタリア語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者には tu で話す（Inserisci un nome. / la tua risposta）。Lei と、性の決まる過去分詞（Sei uscito など）は使わない
- ボタンとメニューは命令形の 2 人称（Copia, Invia, Elimina）。確認の問いは不定形で始める（Eliminare questo worktree?）
- 引用符は “ ”、アポストロフィーは ’、三点リーダーは …。大文字は文の始めと固有の名前だけ
- できなかったことは、目的語があれば「Impossibile + 不定形」（Impossibile salvare il file.）、無ければ「名詞 + non riuscito/a」（Eliminazione non riuscita.）
- 進行中は「名詞 + in corso…」（Eliminazione in corso…）。読み込み・保存と、狭いボタンは名詞だけにする（Caricamento…, Salvataggio…, Installazione…）
- 数の形は [one] と *[other]。外来語（repository, worktree, branch, commit, file, token, prompt, plugin, server, account, skill, chat）は複数でも形が変わらないので、ほかの語も変わらなければ分けずに 1 つだけ書く
- 外来語の性：skill・chat・Reaction・PR・issue は女性、ほかは男性。gasho-daemon と gasho-hub には冠詞を付けない
- 時刻の前は「alle ore { $time }」か「: 」にする（alle だけだと、1 時台が正しくない）。日付の前に il を置かない（8 日と 11 日が正しくない）。「: 」か「( )」で書く
- 名前の前に、名詞と縮まる前置詞（dal, del）を置かない。da { $name }・su { $name }・({ $name }) の形にする
- パーセントは、数との間を空けない（0,1%）

## 用語

| 英語 | イタリア語 | 注 |
| --- | --- | --- |
| working server | server di lavoro | 複数も同じ形 |
| Gasho server | server Gasho | server だけで書かない |
| device | dispositivo | |
| terminal | terminale | |
| register this device | registra questo dispositivo | |
| registration code | codice di registrazione | |
| unregister | revoca la registrazione | Annulla（Cancel）と区別するため、annulla は使わない |
| update | aggiorna, aggiornamento | |
| revert | ripristina | 「ripristina la versione …」 |
| offline | offline | |
| repository | repository | 男性。複数も同じ形 |
| add a repository | aggiungi un repository | registra とは言わない |
| remove | rimuovi | 一覧から除く。elimina と使い分ける |
| delete | elimina | |
| worktree | worktree | 男性。複数も同じ形 |
| branch | branch | 男性。複数も同じ形 |
| folder | cartella | |
| viewer | visualizzatore | |
| trust | considera attendibile | 形容詞は attendibile（VS Code と同じ） |
| heading | intestazione | |
| your own statuses | stati personalizzati | |
| location | posizione | |
| session | sessione | |
| start | avvia | |
| reopen | riapri | |
| pause | metti in pausa | 状態は in pausa |
| resume | riprendi | 「再開中」は Ripresa in corso |
| fork | fork, crea fork | 名詞は男性 |
| conversation | conversazione | |
| past conversations | conversazioni passate | |
| chat | chat | 女性。Just Chat の会話だけに使う |
| prompt | prompt | 男性。複数も同じ形 |
| message | messaggio | |
| reply | risposta | |
| turn | turno | |
| message box | casella del messaggio | |
| attachment | allegato | |
| attach | allega | |
| schedule | programma | |
| agent | agente | |
| subagent | subagente | |
| tool | strumento | |
| tool call | chiamata a strumento | 複数は chiamate a strumenti |
| skill | skill | 女性。複数も同じ形 |
| message along the way | messaggio intermedio | |
| steps | passaggi | |
| running in the background | in esecuzione in background | |
| the official app | l’app ufficiale | |
| waiting for you | in attesa di te | 狭い所では In attesa |
| ready for input | pronta per l’input | sessione に合わせて女性形 |
| working | al lavoro | 性・数で変わらない |
| idle | inattivo | worktree は inattivi、sessione は inattive |
| done | completato | |
| unknown | sconosciuto | |
| permission request | richiesta di autorizzazione | 権限は autorizzazione |
| allow | consenti | |
| deny | nega | |
| question | domanda | |
| plan | piano | |
| approve | approva | |
| view | visualizza, visualizzazione | Senju の権限の名前は名詞にする。撮った画面は screenshot（schermata はアプリの画面） |
| control | controlla, controllo | 「確かめる」は verifica、ログを見るのは consulta にして区別する。操作をほかのセッションに移すのは trasferisci |
| interrupted | interrotto | 止める操作は interrompi |
| account | account | 男性 |
| log in | accedi | |
| log out | esci | 「Uscire da { $name }?」。アプリを終えるのは chiudi |
| login | accesso | |
| logout | uscita | |
| usage | utilizzo | |
| limit | limite | 上限が戻ることは reset |
| weekly limit | limite settimanale | |
| model | modello | |
| API connection | connessione API | |
| Home | Home | |
| Settings | Impostazioni | |
| Devices | Dispositivi | |
| Plugins | Plugin | |
| sidebar | barra laterale | |
| footer | piè di pagina | |
| tab | scheda | カードとタイルは riquadro にして区別する |
| notification | notifica | |
| log | log | |
| plugin | plugin | 男性。複数も同じ形 |
| automation | automazione | |
| draft | bozza | |
| paused | in pausa | |
| install | installa | |
| enable | attiva | |
| disable | disattiva | |
| More tools | Altri strumenti | |
| default | predefinito | |
| Reset to default | Ripristina predefinito | 指すものに合わせて変える（dimensione なら Ripristina predefinita） |
| filter | filtra | |
| sort | ordina | |
| reorder | riordina | |
| pin | blocca | タブだけに使う（Chrome と同じ） |
| unpin | sblocca | |
| Cancel | Annulla | |
| Undo | Annulla | macOS・Windows・Gmail とも、Cancel と同じ語 |
| Copy | Copia | |
| Send | Invia | |
| orchestration | orchestrazione | |
| orchestrator | orchestratore | 男性 |
| role | ruolo | 男性。複数は ruoli |
| candidate | candidato | 男性。複数は candidati |
| hand over | passa le consegne | 名詞は passaggio di consegne、受け取る側は subentrare |
| built-in | integrato | valori predefiniti integrati のように名詞に合わせる。設定の一覧の「組込のまま」は senza modifiche、「変更あり」は con modifiche |
