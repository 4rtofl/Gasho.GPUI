<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：フィンランド語

[用語集](../glossary.md)の語の、フィンランド語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者には sinä で話すが、人称代名詞は書かず、動詞の形だけで表す（例外は Odottaa sinua）。ボタンとメニューは命令形（Kopioi、Lähetä、Poista）
- 引用符は ” ”（どちらも ”）、アポストロフィーは ’。GitHub や Claude Code は、正書法どおりに格語尾を付ける（GitHubissa、Claude Coden、gasho-hubiin）。PR と URL はコロンを入れる（PR:n、URL:n）
- 差し込みには格語尾を付けられないので、前に名詞を置いて、その名詞を変化させる（työpalvelimella { $server }、versioon { $version }）。「{ $name } を消しますか」のような文は、目的語が主格のままでよい受動態にする（Poistetaanko { $name }?、{ $name } poistettiin.）
- できなかったことは「名詞 + ei onnistunut」（Tallennus ei onnistunut）、いつもできないことは「ei onnistu」「ei voi」。進行中は受動態の現在（Ladataan…）、済んだことは受動態の過去分詞（Tallennettu）
- 数の形は one と other。other のあとは単数分格（{ $count } istuntoa）。kuluttua のように属格になるときは、2 つの形が同じになるので分けない
- 長い語が多いので、短い語を選ぶ（repositorio ではなく repo、komentotulkki ではなく shell）。語の途中で略さない
- 日付は「6. jouluk. 2026」、数字だけなら「6.12.2026」。時刻の前には klo を付ける（klo 9:05）。時間の短い書き方は s・min・h
- 大きさは t・kt・Mt・Gt と書く（MiB はそのまま）。% の前には空白を入れる
- セッションの上のヘッダーは yläpalkki、画面全体のことは käyttöliittymä と書く
- ennen kuin の前にはコンマを入れる（Yhteys katkesi, ennen kuin …）
- アプリの画面は sivu（Laitteet-sivu）、Senju が見る端末の画面は näyttö と書き分ける

## 用語

| 英語 | フィンランド語 | 注 |
| --- | --- | --- |
| working server | työpalvelin | 複数は työpalvelimet。palvelin だけにしない |
| Gasho server | Gasho-palvelin | |
| device | laite | 「この端末」は tämä laite |
| terminal | pääte | 属格は päätteen、「端末で」は päätteessä |
| register this device | rekisteröi tämä laite | |
| registration code | rekisteröintikoodi | |
| unregister | poista rekisteröinti | |
| update | päivitä | 名詞は päivitys |
| revert | palauta | |
| offline | offline-tilassa | 札では Offline |
| repository | repo | 開発者のふだんの言い方。repon、repoa、repot、repoja |
| add a repository | lisää repo | |
| remove | poista luettelosta | 一覧から除くとき。プラグインと添付は poista |
| delete | poista | |
| worktree | worktree | filee と同じ変化で前舌の語尾：worktreen、worktreetä、worktreessä、worktreet、worktreitä |
| branch | haara | |
| folder | kansio | |
| viewer | katseluohjelma | |
| trust | luota | 入格を取る（luota kansioon） |
| heading | otsikko | |
| your own statuses | omat tilat | |
| location | sijainti | |
| session | istunto | |
| start | käynnistä | |
| reopen | avaa uudelleen | |
| pause | tauota | 状態は tauolla。keskeytä は interrupt に使う |
| resume | jatka | Resuming は jatketaan |
| fork | forkkaa | 名詞は forkki。haara（ブランチ）と紛れるので haarauta は使わない |
| conversation | keskustelu | |
| past conversations | aiemmat keskustelut | |
| chat | chat | Just Chat の会話だけ。chatin、chattia、chatit、chatteja |
| prompt | kehote | 属格は kehotteen、分格は kehotetta |
| message | viesti | |
| reply | vastaus | |
| turn | vuoro | 番号は後ろ（vuoro { $turn }） |
| message box | viestikenttä | |
| attachment | liite | 複数は liitteet |
| attach | liitä | 貼り付けも liitä。目的語で区別する（liitä tiedosto、liitä koodi） |
| schedule | ajasta | 名詞は ajastus |
| agent | agentti | |
| subagent | aliagentti | |
| tool | työkalu | |
| tool call | työkalukutsu | |
| skill | taito | |
| message along the way | väliviesti | |
| steps | vaiheet | |
| running in the background | käynnissä taustalla | |
| the official app | virallinen sovellus | |
| waiting for you | odottaa sinua | 狭い所では Odottaa |
| ready for input | valmis uuteen kehotteeseen | Valmis（完了）だけにしない |
| working | työskentelee | |
| done | valmis | |
| unknown | tuntematon | 文の中では ei tiedossa |
| permission request | lupapyyntö | |
| allow | salli | |
| deny | kiellä | 済んだことは kielletty |
| question | kysymys | |
| plan | suunnitelma | |
| approve | hyväksy | |
| view | katselu | 動詞は katsella |
| control | ohjaus | 動詞は ohjata |
| interrupted | keskeytetty | |
| account | tili | |
| log in | kirjaudu | 名詞は kirjautuminen |
| log out | kirjaudu ulos | 名詞は uloskirjautuminen |
| usage | käyttö | |
| limit | raja | weekly limit は viikkoraja |
| model | malli | |
| API connection | API-yhteys | |
| Home | Etusivu | |
| Settings | Asetukset | |
| Devices | Laitteet | |
| Plugins | Lisäosat | |
| sidebar | sivupalkki | |
| footer | alapalkki | |
| tab | välilehti | |
| notification | ilmoitus | |
| log | loki | |
| plugin | lisäosa | |
| automation | automaatio | |
| draft | luonnos | |
| paused | tauolla | |
| install | asenna | |
| enable | ota käyttöön | 状態は käytössä |
| disable | poista käytöstä | 状態は pois käytöstä |
| More tools | Muut työkalut | Lisää työkaluja は「道具を足す」とも読めるので使わない |
| default | oletus | Reset to default は Palauta oletus |
| filter | suodata | |
| sort | lajittele | 手で並べ替える reorder は muuta järjestystä（短くする所では järjestä） |
| pin | kiinnitä | |
| unpin | poista kiinnitys | |
| Cancel | Peruuta | |
| Undo | Kumoa | |
| Copy | Kopioi | |
| Send | Lähetä | |
| orchestration | orkestrointi | 起動の項目は Käynnistä orkestrointi |
| orchestrator | orkestroija | セッションやモデルを指す。属格は orkestroijan |
| role | rooli | |
| candidate | ehdokas | 属格は ehdokkaan、複数は ehdokkaat |
| hand over | siirrä | ボタンは Siirrä ja jatka、名詞は siirto。作業を任せるのは delegoi（delegoitu työ） |
| built-in | sisäänrakennettu | 組込の既定は sisäänrakennetut oletukset。モデルの特徴を組込に戻すボタンは Palauta oletus |
