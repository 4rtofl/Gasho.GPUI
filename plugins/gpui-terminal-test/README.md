<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# GPUI ターミナル試験

端末に対応した試験用の gasho-hub と gasho-daemon を使います。リポジトリのルートで、試験用 Hub にこのプラグインを登録します。

```sh
gasho-hub plugin add --link "$PWD/plugins/gpui-terminal-test"
```

ターミナルの画面は、GPUI に組み込んであります。プラグインには component が 1 つは要るので、`app.wasm` には、中身の無い component（8 バイトの頭だけ）を置いています。動かすコードは入っていません。

1. GPUI のプラグイン画面で「GPUI ターミナル試験」を有効にします。セッションのヘッダーにある端末アイコンを押します。
2. `pwd` を入力して Enter を押し、表示されたパスがセッションのフォルダーと一致することを確かめます。
3. `stty size` を実行します。ウィンドウの高さやパネルの幅を変え、もう一度実行して行数や列数が変わることを確かめます。
4. `printf '再接続の目印\\n'` を実行します。パネルを閉じて開き直したときと、GPUI が Hub に再接続したときに、目印とプロンプトが戻ることを確かめます。
5. 「シェルを終了」を押し、終了の理由と「開き直す」が表示されることを確かめます。

権限の無い場合を試すには、試験用プラグインのコピーを作り、コピーの `gasho-plugin.json` の `permissions` から `terminal` を削除して登録し直します。パネルを開くと、権限が無い理由が表示されます。
