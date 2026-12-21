# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

# アプリが届けること（Requirement）、外から決まっている枠（Constraint）、いつも守ること（Invariant）。

import ael
import ael.impl
import ael.ref

ael.Requirement("pair_and_stay_connected") {
    title = "登録してつなぎ続ける"
    statement = "利用者は登録コードで端末を gasho-hub に登録し、アプリは起動のたびに登録を確かめて /ws/client につなぎ続ける。"
}

ael.Requirement("work_with_sessions") {
    title = "セッションを見て操作する"
    statement = "利用者はマシンごとのセッションを一覧し、会話を読み、入力・権限の確認・質問に答えられる。"
}

ael.Requirement("same_answers_as_gasho_web") {
    title = "Gasho.Web と同じ答え"
    statement = "同じ入力に対して、画面の計算（Markdown の読み・照合・検査など）は gasho-web と同じ答えを返す。"
}

ael.Constraint("hub_only") {
    title = "gasho-hub にだけつなぐ"
    category = "compatibility"
    statement = "アプリは gasho-hub の /api/ と /ws/client にだけつなぎ、gasho-daemon には直接つながない。"
    description = "覚えた URL が gasho-hub として答えないときは、同じ所の /.well-known/gasho-hub を 1 回だけ聞く（4rtofl/Gasho.Epic#4、4rtofl/Gasho.GPUI#1）。"
    scope = [ref.component("hub_client"), ref.component("ui")]
}

ael.Constraint("three_platforms") {
    title = "3 つの OS"
    category = "platform"
    statement = "アプリは macOS（Apple シリコン）・Linux（x86_64）・Windows（x86_64）で build し、試験し、動かす。"
    description = "CI の clippy・test（linux-x64）、darwin-arm64、windows-x64 がそれぞれを確かめる（4rtofl/Gasho.GPUI#1）。"
    scope = [ref.component("library"), ref.component("ui")]
}

ael.Invariant("stop_when_unauthorized") {
    title = "認められなければ止まる"
    category = "security"
    statement = "gasho-hub がトークンを認めないとき、/ws/client の接続はつなぎ直さずに Unauthorized を知らせて止まる。"
    description = "close 4401 と、ハンドシェイクの 401 の 2 つ。ほかの切れ方では、間隔を延ばしながらつなぎ直す。"
    scope = [ref.component("hub_client")]
}

impl.Bind(ref.invariant("stop_when_unauthorized")) {
    verified_by = [
        impl.symbol("stops_at_close_4401", file = "tests/ws.rs", purpose = "close 4401 のあと Unauthorized が届き、300ms のあいだ次の接続が来ないことを確かめる。")
        impl.symbol("stops_at_401_from_the_handshake", file = "tests/ws.rs", purpose = "ハンドシェイクの 401 で Unauthorized が届き、1 秒のうちにスレッドが終わり、/ws/client を 1 回しか聞かないことを確かめる。")
    ]
    unverified = [impl.Gap {reason = "画面が Unauthorized を受けて登録の画面に戻ることは、ライブラリの試験では確かめていない。"}]
}

ael.Invariant("no_stale_commands_after_reconnect") {
    title = "切れた接続の送りものを捨てる"
    category = "consistency"
    statement = "切れた接続に積んだ入力や許可は、次の接続では送らず、つながっていないあいだの send は失敗する。"
    scope = [ref.component("hub_client")]
}

impl.Bind(ref.invariant("no_stale_commands_after_reconnect")) {
    verified_by = [
        impl.symbol("a_command_queued_on_a_lost_connection_is_not_sent_on_the_next", file = "tests/ws.rs", purpose = "pong を待つあいだに積んだ入力が、切れた接続にも次の接続にも出ず、再接続待ちの send が Err になることを確かめる。")
    ]
}

ael.Invariant("well_known_asked_once") {
    title = "well-known は 1 回だけ"
    category = "liveness"
    statement = "覚えた URL が gasho-hub として答えないとき、/.well-known/gasho-hub をたどるのは 1 回だけで、互いを指す先で回り続けない。"
    scope = [ref.component("hub_client")]
}

impl.Bind(ref.invariant("well_known_asked_once")) {
    verified_by = [
        impl.symbol("follows_the_well_known_once", file = "tests/hub.rs", purpose = "互いを指す 2 つの gasho-web で、2 つめの well-known を聞かずにエラーになることを確かめる。")
    ]
}

ael.Invariant("config_readable_only_by_the_user") {
    title = "設定は本人だけが読める"
    category = "security"
    statement = "トークンを入れた設定ファイルは、Unix では本人だけが読み書きでき、作ったフォルダーも本人だけが開ける。"
    description = "ファイルは 0600、アプリが作るフォルダーは 0700。すでにあるフォルダーの権限は変えない。"
    scope = [ref.component("local_config")]
}

impl.Bind(ref.invariant("config_readable_only_by_the_user")) {
    verified_by = [
        impl.symbol("only_the_user_can_read_it", file = "tests/config.rs", purpose = "保存したファイルが 0600、フォルダーが 0700 になり、0644 にしたあと保存し直すと 0600 に戻ることを確かめる。")
    ]
    unverified = [impl.Gap {reason = "Windows（%APPDATA%）では、ファイルの権限を変えず、試験も無い。"}]
}

ael.Invariant("only_hub_client_speaks_http") {
    title = "HTTP の crate は接続だけが使う"
    category = "consistency"
    statement = "HTTP・WebSocket の crate（ureq・tungstenite など）を使うのは gasho-hub との接続の component だけにする。"
    description = "ライブラリの中では forbids で確かめている。バイナリの ui は今これを破っているので、ui には forbids を置いていない。"
    scope = [ref.component("hub_client"), ref.component("ui")]
}

impl.Bind(ref.invariant("only_hub_client_speaks_http")) {
    unverified = [
        impl.Gap {reason = "今のコードが破っている：src/ui/mod.rs の Root が ureq::Agent を持ち、hub の関数に渡している。src/ui/accounts.rs と src/ui/dialogs/account_add.rs は URL を tungstenite::http::Uri で読む。直すまで ui に http_stack の forbids を置けない。"}
    ]
}
