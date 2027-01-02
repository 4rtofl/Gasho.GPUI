<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# toki pona の用語集

toki pona（トキポナ）の訳は、下の「単語」と「名前」だけで書きます。ほかの単語を使うと、`node scripts/check-translations.ts`（CI の `fmt`）が落ちます。日本語の文にラテン文字で書いてある名前（worktree・GitHub・`gh auth login` など）は、下に無くても、同じ id の訳にそのまま書けます。

## 書き方

- 文の始めも小文字で書きます。大文字にするのは名前だけです
- ボタンは `o` で始めます（`o awen`）。状態の名前には `o` を付けません（`pini`）
- Gasho は自分を `mi`、使う人を `sina` と言います。「〜しています…」は `mi … `、「〜できませんでした」は `mi ken ala …` です
- ボタンや見出しでも、使う人は `sina` と書きます。`mi` にすると、Gasho のものを指します（「編集を捨てる」は `o weka e ante sina`）
- 数は数字で書き、`mute`・`tu`・`luka` に置き換えません。数字は名詞の後ろに置きます（`tenpo pali 12`）。`wan` は「部分」と「一つになる」の意味でだけ使います
- 「〜しています」と「〜しました」は同じ形になるので、途中のほうに `…` を付けます（`mi clone…`・`mi clone`）
- 「使われた」は、使ったものを主語にして `ona li kepeken e nimi lili` のように書きます。`nimi lili li kepeken` は「トークンが使う」になります
- 時間の長さは `h`・`min`・`s` で書きます
- 文の中の名前の前には、それが何かを表す語を置きます（`ilo Claude Code`・`ilo GitHub`・`poki worktree`・`lipu PR`）。ボタンや見出しでは省けます
- 同じ画面に出る別の操作を、同じ文にしません。完了・停止・閉じるは、どれも `pini` にできるので、下の表のとおりに分けます

## 操作

| 日本語 | toki pona | もとの意味・使い分け |
| --- | --- | --- |
| 許可 | `o ken` | できるようにする |
| 今後も許可 | `tenpo ale la o ken` | いつでも、できるようにする |
| 拒否・断る | `o ken ala` | できなくする |
| 送信 | `o pana` | 渡す |
| 停止・止める・中断（作業） | `o pini e pali` | 作業を終わらせる。`o pini` だけにしない |
| 終了（セッション） | `o pini e tenpo pali` | |
| 削除 | `o weka` | フォルダーやデータが消える |
| 登録する・追加する・入れる | `o kama jo` | 手に入れる |
| 登録を外す・取り消す | `o jo ala` | 持たなくする。フォルダーは残る |
| 閉じる・隠す・畳む | `o len` | 覆う。見えなくするだけで、何も終わらない |
| 開く・起動する・始める | `o open` | |
| 開き直す・もう一度始める | `o open sin` | |
| 表示する・見る | `o lukin` | |
| キャンセル | `ala` | いいえ |
| やめる（しないでおく） | `o pali ala` | |
| 保存 | `o awen` | 保つ |
| 変更する・編集・切り替える | `o ante` | |
| 名前を変更 | `o ante e nimi` | |
| 更新 | `o sin` | 新しくする |
| 戻す（前の版に） | `o kepeken sin` | また使う |
| 元に戻す | `o tawa tenpo pini` | 前の時に行く |
| 戻る（前の画面に） | `o tawa monsi` | 後ろへ行く |
| 有効にする・動かす・再開 | `o kama pali` | 働き始める |
| 無効にする・休止 | `o lape` | 眠る。`o pini e pali` と違い、また動かせる |
| もう一度（やり直す） | `o pali sin` | |
| 再読み込み | `o lukin sin` | |
| コピー | `o pali sama` | 同じものを作る |
| 切り取り | `o pali sama, o weka` | 同じものを作ってから消す |
| 貼り付け | `o pana lon ni` | ここに置く。送信の `o pana` だけにしない |
| すべて選択 | `o wile e ale` | |
| 探す・絞り込む | `o alasa` | |
| 添付する | `o jo e lipu` | ファイルを持つ。`o pana` にしない |
| 答える（質問に） | `o pana e sona` | |
| ログイン・ログアウト | `o kama insa`・`o tawa selo` | 中に入る・外に出る |
| つなぐ・つなぎ直す | `o linja`・`o linja sin` | |
| フォーク | `o kama tu` | 2 つに分かれる |
| 信頼する | `o pilin pona` | |
| 既読にする | `o awen e ni: sina lukin e …` | 使う人が見たことを残す。通知の見出しのボタンは、幅が足りないので `o lukin pini e ale`（見終わったことにする） |
| 予約する | `o pana lon tenpo kama` | あとの時に渡す |
| タブを固定する | `o awen lon open` | 始めのほうに置いておく |
| 司令塔を引き継いで続行・切り替えない | `o ante, o awen pali`・`o ante ala` | |
| 初期設定に戻す | `o tawa nasin open` | 始めのしかたに行く |

## 状態

| 日本語 | toki pona | もとの意味・使い分け |
| --- | --- | --- |
| 作業中・実行中 | `pali` | |
| 完了 | `pini` | |
| 確認待ち | `wile e sina` | 使う人が要る |
| 入力待ち・待機中 | `awen` | 次の指示を待っている |
| 送信待ち | `pana kama` | これから送る |
| 休止中・停止中（Reactions） | `lape` | |
| オン・オフ | `open`・`lape` | |
| エラー・失敗 | `pakala` | |
| 成功・承認（レビュー） | `pona` | |
| 不明 | `sona ala` | |
| 接続中・オフライン | `linja`・`linja ala` | 線がある・線が無い |
| バックグラウンドで実行中 | `pali lon monsi` | 後ろで働く |
| 既定 | `nanpa wan` | いちばんの |
| 組込（Gasho に始めからあるもの）・独自 | `tan ilo Gasho`・`tan sina` | |
| おすすめ・推奨 | `pona` | |
| 固定（Effort） | `ante ala` | 変わらない |

## 物

| 日本語 | toki pona | もとの意味・使い分け |
| --- | --- | --- |
| ホーム | `tomo` | 家 |
| 設定 | `nasin ilo` | 道具のしかた |
| プラグイン | `ilo sin` | 足した道具。「新しい端末」は `ilo ante` にする |
| 端末（Gasho を使う機械） | `ilo` | 「この端末」は `ilo ni` |
| working server | `ilo pali` | 働く機械 |
| Gasho サーバー | `ilo lawa Gasho` | まとめる機械 |
| 端末・ターミナル（文字の画面） | `ilo sitelen` | |
| ブラウザ | `ilo lipu` | |
| 公式アプリ | `ilo Anthropic` | |
| アカウント | `nimi jan` | 人の名前 |
| セッション | `tenpo pali` | 作業の時間 |
| 会話 | `toki` | |
| 言語 | `nasin toki` | 話し方。言語の名前は `toki Inli`（英語）のように書く |
| テーマ・配色 | `nasin kule` | 色のしかた |
| 音・再生・一時停止 | `kalama`・`o kalama`・`o lape` | |
| 音を出す機器 | `ilo kalama` | |
| ライト（明るい配色） | `walo` | 白 |
| 説明（題の横の「i」） | `sona` | |
| チャット（Just Chat） | `toki musi` | 気楽な話 |
| 指示 | `wile` | してほしいこと |
| 発言・コメント | `toki lili` | |
| やりとり | `wan toki` | 会話の一部。「3 件目」は `nanpa 3` |
| 返答 | `toki pi jan ilo` | |
| エージェント・サブエージェント | `jan ilo`・`jan ilo lili` | 機械の人 |
| オーケストレーション | `lawa kulupu` | まとまりを率いること |
| 司令塔 | `jan ilo lawa` | まとめる、機械の人 |
| 役割 | `nimi pali` | 作業の名前 |
| 任せた作業 | `pali pana` | 渡した作業 |
| ツール（エージェントが使う） | `ilo luka` | 手の道具。`ilo` だけにすると端末と区別が付かない |
| スキル | `sona pali` | 作業の知識 |
| 質問 | `toki seme` | 「何？」という話 |
| 権限の確認 | `wile ken` | してよいかの願い |
| 計画 | `nasin pali` | 作業のしかた |
| ゴール | `pini wile` | 望む終わり |
| 作業の工程 | `wan pali` | 作業の部分 |
| モデル | `lawa sona` | 考える頭 |
| モデルの特徴・得意なこと | `pona pi lawa sona`・`pali pona` | |
| メモ | `sitelen awen` | 取っておく、書いたもの |
| 通知 | `toki kama` | 届く話 |
| トークン | `nimi lili` | 小さな語 |
| コンテキスト | `poki toki` | 会話の入れ物 |
| 使用量・上限 | `mute kepeken`・`selo kepeken` | 使った量・使える境 |
| プラン（契約） | `esun` | `esun Pro` |
| 費用 | `mani` | |
| メモリ・データベース | `sona ilo`・`poki sona` | |
| バージョン | `nanpa ilo` | |
| 登録コード・ログインのコード・API キー | `nimi len` | 隠す語 |
| コマンド | `nimi lawa` | 命じる語 |
| 一覧 | `kulupu` | |
| 見出し（サイドバー） | `nimi kulupu` | まとまりの名前 |
| サイドバー・フッター・ヘッダー・タブ | `poka`・`noka`・`sewi`・`lipu lili` | |
| 入力欄 | `poki sitelen` | 書く箱 |
| ボタン | `nena` | |
| メニュー | `pali ken` | できること |
| 開始画面 | `lipu open` | |
| ビューアー | `lukin suli` | 大きく見ること |
| ファイル・フォルダー | `lipu`・`poki` | |
| 圧縮ファイル | `lipu poki` | ファイルの入ったファイル |
| メール・添付 | `lipu toki`・`lipu poka` | 話のファイル・横のファイル |
| 画像・動画・図 | `sitelen`・`sitelen tawa`・`sitelen` | |
| 表 | `lipu nanpa` | |
| 画面（Senju） | `sitelen ilo` | 見るは `lukin`、操作するは `lawa` |
| 自動処理 | `pali ilo` | |
| 出来事 | `ijo kama` | |
| 記録（会話・動いた記録） | `lipu toki`・`lipu pali` | |
| キャッシュ | `poki awen` | 取っておく入れ物 |
| 絵文字 | `sitelen pilin` | |
| 合掌モード | `nasin luka` | 手のしかた |

## Git

| 日本語 | toki pona | もとの意味・使い分け |
| --- | --- | --- |
| リポジトリ | `poki pali` | 作業の入れ物 |
| worktree | `poki worktree` | |
| ブランチ・上流 | `palisa`・`palisa mama` | 枝・親の枝 |
| コミット | `ante awen` | 保った変更 |
| 未コミットの変更 | `ante pi awen ala` | 保っていない変更 |
| マージ | `kama wan` | 一つになる |
| レビュー | `lukin` | 見ること。「レビューの依頼」は `wile lukin` |
| push・clone | `push`・`clone` | Git のコマンドの名前なので訳さない |

## 日時

| 日本語 | toki pona |
| --- | --- |
| 今・さっき | `tenpo ni` |
| 昨日・今日・明日 | `tenpo suno pini`・`tenpo suno ni`・`tenpo suno kama` |
| 3 分前・3 分後 | `3 min pini`・`3 min kama` |
| 3 日前・3 日後 | `suno 3 pini`・`suno 3 kama` |
| 週・月・年 | `tenpo esun`・`tenpo mun`・`tenpo sike` |
| 2026年12月6日 | `sike 2026 mun 12 suno 6` |
| 日〜土 | `suno`・`mun`・`seli`・`telo`・`kasi`・`mani`・`ma` |

## 単語

公式の本『Toki Pona: The Language of Good』の単語のうち、画面の文に使うものです。

`a`・`ala`・`alasa`・`ale`・`anpa`・`ante`・`anu`・`awen`・`e`・`en`・`esun`・`ijo`・`ike`・`ilo`・`insa`・`jaki`・`jan`・`jo`・`kalama`・`kama`・`kasi`・`ken`・`kepeken`・`kiwen`・`kon`・`kule`・`kulupu`・`kute`・`la`・`lape`・`lawa`・`len`・`li`・`lili`・`linja`・`lipu`・`lon`・`luka`・`lukin`・`lupa`・`ma`・`mama`・`mani`・`mi`・`monsi`・`mun`・`musi`・`mute`・`nanpa`・`nasa`・`nasin`・`nena`・`ni`・`nimi`・`noka`・`o`・`ona`・`open`・`pakala`・`pali`・`palisa`・`pana`・`pi`・`pilin`・`pimeja`・`pini`・`poka`・`poki`・`pona`・`sama`・`seli`・`selo`・`seme`・`sewi`・`sike`・`sin`・`sina`・`sinpin`・`sitelen`・`sona`・`suli`・`suno`・`supa`・`tan`・`taso`・`tawa`・`telo`・`tenpo`・`toki`・`tomo`・`tu`・`utala`・`walo`・`wan`・`wawa`・`weka`・`wile`

## 名前

日本語の文に出てこなくても、訳に書ける名前と記号です。

- 言語の名前：`Inli`（英語）・`Nijon`（日本語）・`Intonesija`（インドネシア語）・`Malasija`（マレー語）・`Seki`（チェコ語）・`Tansi`（デンマーク語）・`Tosi`（ドイツ語）・`Epanja`（スペイン語）・`Kanse`（フランス語）・`Italija`（イタリア語）・`Mosijo`（ハンガリー語）・`Netelan`（オランダ語）・`Nosiki`（ノルウェー語）・`Posuka`（ポーランド語）・`Lomani`（ルーマニア語）・`Sumi`（フィンランド語）・`Wensa`（スウェーデン語）・`Wije`（ベトナム語）・`Tuki`（トルコ語）・`Elena`（ギリシャ語）・`Lusi`（ロシア語）・`Ukawina`（ウクライナ語）・`Isale`（ヘブライ語）・`Alapi`（アラビア語）・`Insi`（ヒンディー語）・`Panla`（ベンガル語）・`Tawi`（タイ語）・`Anku`（韓国語）・`Potuke`（ポルトガル語）・`Sonko`（中国語）。国の名前は `Pasila`（ブラジル）
- 製品：`Gasho`・`Anthropic`・`Claude`・`GitHub`
- 画面の言葉：`worktree`・`Effort`
- 単位と通貨：`h`・`min`・`s`・`K`・`M`・`B`・`T`・`CN`
