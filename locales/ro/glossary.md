<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：ルーマニア語

[用語集](../glossary.md)の語の、ルーマニア語での訳です。語の意味は、そちらにあります。

## 決まり

- 引用符は „ ”。三点リーダーは `…`。ș・ț はコンマ下の字を使い、セディーユの ş・ţ は使わない
- 利用者に頼む文は、2 人称複数の動詞で書く（Verificați…、Actualizați…）。dvs.・dumneavoastră は書かず、「あなたの」は省くか、言い換える。発言の見出しの「あなた」は、Gmail と同じ Eu
- ボタン・メニュー・操作の名前のダイアログの題・検索の欄は、2 人称単数の命令形（Copiază、Șterge、Caută…）。確かめる問いは 2 人称複数（Ștergeți…?）
- 進行中は「Se …」（Se salvează…）、「〜できませんでした」は「Nu s-a putut …」、「〜できません」は「Nu se poate …」
- 数の形は [one]・[few]・*[other] の 3 つ。*[other] は、数のあとに de を入れる（{ $count } de fișiere）。MB・min・h などの記号の前には de を入れない
- 文字列で渡る数は、形を選べないので、「Tokeni: { $total }」のように名詞を前に置く
- 差し込みの名前には語尾を付けられないので、前置詞（pe、din、pentru）か名詞のあとに置く（pe { $server }、runda { $turn }）
- 英語のままの語の複数と冠詞は、読みと綴りが合う語には直接（pluginuri、commituri、forkul、tokeni）、合わない語にはハイフンで付ける（worktree-uri、issue-uri、PR-ul、URL-ul）
- 「この機械」（this machine）が working server を指すときは、acest server de lucru と書く。acest computer は、手元の PC と読まれるので使わない。Gasho サーバーの動く機械は computerul serverului Gasho
- セッションと会話の終了は a (se) încheia、シェルとターミナルの終了は a (se) opri、Claude Code を閉じるのは a închide
- 状態の名前は、指す名詞の性に合わせる。sesiune・rundă・automatizare は女性（Finalizată、Activă）、răspuns・PR・worktree は中性（Finalizat）。Lucrează・Vă așteaptă は性で変わらない
- 日付は「6 dec. 2026」、曜日は「joi, 6 dec. 2026」の順

## 用語

| 英語 | ルーマニア語 | 注 |
| --- | --- | --- |
| working server | server de lucru | 複数は servere de lucru。serverul Gasho と必ず書き分け、server だけにしない |
| Gasho server | serverul Gasho | |
| device | dispozitiv | |
| terminal | terminal | |
| register this device | a înregistra acest dispozitiv | ボタンは Înregistrează |
| registration code | cod de înregistrare | |
| unregister | a anula înregistrarea | ボタンは Anulează înregistrarea |
| update | a actualiza | ボタンは Actualizează、札は Actualizare |
| revert | a reveni la | 版を戻すとき |
| offline | offline | |
| repository | depozit | 複数は depozite |
| add a repository | a adăuga un depozit | |
| remove | a elimina | 一覧から除く・プラグインを外す。ファイルが消える șterge と使い分ける |
| delete | a șterge | |
| worktree | worktree | 中性。worktree-ul、worktree-uri |
| branch | ramură | 複数は ramuri |
| folder | folder | 複数は foldere |
| viewer | vizualizator | |
| trust | a avea încredere în | 形容詞は de încredere、ボタンは Acordă încredere |
| heading | secțiune | サイドバーで worktree を分ける名前 |
| your own statuses | stări proprii | |
| location | locație | |
| session | sesiune | 複数は sesiuni |
| start | a porni | |
| reopen | a redeschide | |
| pause | a pune în pauză | 状態は În pauză |
| resume | a relua | |
| fork | fork | する は a crea un fork、複数は forkuri |
| conversation | conversație | |
| past conversations | conversații anterioare | |
| chat | chat | 複数は chaturi |
| prompt | prompt | 複数は prompturi |
| message | mesaj | |
| reply | răspuns | |
| turn | rundă | 番号は runda { $turn } |
| message box | caseta de mesaj | |
| attachment | atașament | |
| attach | a atașa | |
| schedule | a programa | |
| agent | agent | |
| subagent | subagent | |
| tool | instrument | |
| tool call | apel de instrument | 複数は apeluri de instrumente |
| skill | abilitate | 複数は abilități |
| message along the way | mesaj intermediar | |
| steps | pași | 単数は pas |
| running in the background | rulează în fundal | |
| the official app | aplicația oficială | |
| waiting for you | vă așteaptă | 狭い所も Vă așteaptă |
| ready for input | gata de un nou prompt | 確認待ちの Vă așteaptă と使い分ける |
| working | lucrează | |
| done | finalizat | sesiune・rundă のときは finalizată |
| unknown | necunoscut | |
| permission request | cerere de permisiune | |
| allow | a permite | |
| deny | a refuza | |
| question | întrebare | |
| plan | plan | |
| approve | a aproba | |
| view | a vizualiza | 名詞は vizualizare（Senju） |
| control | a controla | 名詞は control（Senju） |
| interrupted | întrerupt | する は a întrerupe |
| account | cont | 複数は conturi |
| log in | a se autentifica | ボタンは Autentificare。「接続中」の Conectat と混ざらないよう、conectare は使わない |
| log out | a ieși din cont | ボタンは Ieși din cont |
| login | autentificare | |
| logout | ieșire din cont | |
| usage | utilizare | |
| limit | limită | |
| weekly limit | limită săptămânală | |
| model | model | 複数は modele |
| API connection | conexiune API | |
| Home | Acasă | |
| Settings | Setări | |
| Devices | Dispozitive | |
| Plugins | Pluginuri | |
| sidebar | bara laterală | |
| footer | subsol | |
| tab | filă | 複数は file。ファイルは fișier |
| notification | notificare | |
| log | jurnal | |
| plugin | plugin | 複数は pluginuri |
| automation | automatizare | |
| draft | ciornă | |
| paused | în pauză | |
| install | a instala | |
| enable | a activa | |
| disable | a dezactiva | |
| More tools | Alte instrumente | |
| default | implicit | |
| Reset to default | Revino la valoarea implicită | |
| filter | a filtra | |
| sort | a sorta | |
| reorder | a reordona | |
| pin | a fixa | |
| unpin | a anula fixarea | |
| Cancel | Anulează | 「やめる」（Never mind）は Renunță |
| Undo | Anulează acțiunea | Anulează だけだと、キャンセルと同じになる |
| Copy | Copiază | |
| Send | Trimite | |
| orchestration | orchestrare | |
| orchestrator | orchestrator | 冠詞の付いた形は orchestratorul |
| role | rol | 中性。複数は roluri |
| candidate | candidat | 複数は candidați |
| hand over | a preda ștafeta | 名詞は predarea ștafetei、受け取る側は a prelua ștafeta |
| built-in | încorporat | valorile implicite încorporate のように名詞に合わせる。設定の一覧の「組込のまま」は fără modificări、「変更あり」は cu modificări |
