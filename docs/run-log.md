<!--
SPDX-FileCopyrightText: 2027 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 実行ログ

Gasho Canary は、動いているあいだに起きたことを、ログのファイルに残します（[4rtofl/Gasho.Epic#2232](https://github.com/4rtofl/Gasho.Epic/issues/2232)）。あとから「いつ、なぜ切れたか」「なぜ落ちたか」を調べるためのものです。Gasho（Stable）には入っていません（[canary.md](canary.md)）。

書くのは、gasho-daemon などと共通の crate `gasho-log`（Gasho.Daemon のリポジトリの `log/`）です。行の形・切り替え・秘密の隠し方は、Gasho のほかのプログラムと同じです。

## 場所

- Linux：`$XDG_STATE_HOME/gasho/logs/gasho-gpui-canary/`（未設定なら `~/.local/state/gasho/logs/gasho-gpui-canary/`）
- macOS：`~/Library/Logs/gasho/gasho-gpui-canary/`
- Windows：`%LOCALAPPDATA%\gasho\logs\gasho-gpui-canary\`

環境変数 `GASHO_GPUI_RUNLOG` にフォルダーを指定すると、そこに書きます。`off` にすると書きません。`GASHO_GPUI_RUNLOG` が無く、`GASHO_GPUI_CONFIG` で設定ファイルを指したときは、そのファイルのあるフォルダーの `logs/gasho-gpui-canary/` に書きます。試しに動かしたアプリの行が、ふだんのログに混ざらないようにするためです。

ページで動くアプリ（[web-host.md](web-host.md#実行ログ)）と Android のアプリ（[android-host.md](android-host.md#実行ログ)）は、ファイルに書かず、行をホストに渡します。ホストに受け取る口が無ければ、何もしません。

## 形

1 行が 1 つの JSON です。

```json
{"at":"2027-01-02T03:04:05.678Z","level":"info","from":"start","text":"gasho-gpui-canary 1.2.3 started (pid 1234, linux-x86_64)"}
```

- `at`：UTC の時刻
- `level`：`error`・`warn`・`info`・`debug`
- `from`：行を書いた部分。アプリの行は `start`・`stop`・`hub`・`panic`、依存の crate の行は、そのモジュールの名前
- `text`：中身。8 KiB を超えた分は切ります

ファイルの名前は `<UTC の日付>-<番号>.jsonl` です。UTC の日付が替わるか、10 MB になると、次のファイルに替わります。書き終えたファイルは gzip で圧縮し（`.jsonl.gz`）、30 日を過ぎたものと、合計が 50 MB を超えた分の古いものを消します。いま書いているファイルは消しません。

同じフォルダーに、アプリを 2 つ同時に動かしても書けます。1 つのファイルに書くのは、いつも 1 つのプロセスです。

ログに書けないとき（ディスクがいっぱい、権限が無いなど）も、アプリはそのまま動きます。書けなかった行は捨てて数え、また書けるようになったら、その数を 1 行に書きます。

## 残すもの

- 起動（版・プロセスの番号・OS）と終了
- gasho-hub につながったことと、切れた理由。理由は、段階（つながる前か後か）と、終わりのコードか HTTP の状態です。gasho-hub に届かないときなどは、OS のエラーの番号とその文、時間切れ（`timed out`）・名前が見つからない（`host not found`）・`TLS` などの決まった分け方か、アプリがいつも同じに言う文だけです。ページのホストが返した文のように、何が入るか分からないものは、つながる前なら `not opened: no answer`、後なら `cut` とだけ書きます。起動したときの最初の確かめ（`/api/health` と `/api/me`）でつながらない理由も、同じ形で書きます。つなぎ直せないあいだ、同じ理由は 1 回だけ書きます
- panic の場所と理由
- gpui などの依存の crate が crate `log` に出した、警告とエラー。文の中に値が入るものは、書いた場所（ファイルと行）だけです

## 残さないもの

- 会話・入力欄の文・返答の中身・ファイルの中身・プラグインの出力。アプリのコードは、これらをログに渡しません
- panic の理由に、標準ライブラリが引用した文（文字の途中で切ろうとしたときなどの、元の文）。会話かもしれないためです
- gasho-hub が切断の理由に書いた文。会話や登録コードかもしれないためです。gasho-hub がいつも同じ文で返すもの（`crates/core/src/ws.rs` の `CLOSE_REASONS`）だけは残します
- 依存の crate が crate `log` に出した、警告より軽いものと、警告とエラーの文に入る値。読んでいるファイルや URL の中身かもしれないためです
- 秘密。端末のトークンは、読んだときと登録したときに覚え、どの行でも `…` に置き換えます。ほかに、URL の利用者名・パスワード・クエリー、`token` や `Cookie` などの名前の付いた値、API キーや登録コードの形をしたものも置き換えます。フォルダーの道とセッションの ID は残します

次の起動は、ログを開かず、標準出力にも、決まった形のもののほかは何も書きません。標準出力を、起動した側が読むためです。

- 更新用の起動：`--self-update-identify`・`--self-update-replace`（[self-update.md](self-update.md)）
- ファイルを読む起動：`--read-file`・`--take-file`
- `ssh` がパスワードなどを聞くために起動したもの（サーバーセットアップ。環境変数 `GASHO_SSH_ASKPASS`）
- `wasm-check`

更新のあとに開き直したアプリは、同じフォルダーに続けて書きます。
