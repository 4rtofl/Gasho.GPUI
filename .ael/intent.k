# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

# アプリが届けること（Requirement）、外から決まっている枠（Constraint）、いつも守ること（Invariant）。
# 守っていることを確かめる試験は、ここには結ばない（CONTRIBUTING.md の「AEL」）。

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

ael.Requirement("runs_in_a_page") {
    title = "同じ画面をページで動かす"
    statement = "利用者は、デスクトップの Gasho Canary と同じ画面を、wasm32 に組んだアプリとして、ページ（Gasho.iOS の WKWebView）の中で使える。"
}

impl.Bind(ref.requirement("runs_in_a_page")) {
    unverified = [impl.Gap {reason = "ページとの本当のやりとりは、cargo の試験ではなく、CI の Chromium（.github/workflows/wasm.yml の scripts/check-web.ts）で、Node.js の代わりのホストを相手に確かめる。ファイルの選択と共有・通知は、そこでも確かめていない。"}]
}

ael.Requirement("runs_in_an_android_app") {
    title = "同じ画面を Android のアプリで動かす"
    statement = "Android のアプリ（Gasho.Android の gpui-mobile の殻）は、デスクトップの Gasho Canary と同じ画面を、ライブラリとして始められる。"
}

impl.Bind(ref.requirement("runs_in_an_android_app")) {
    unverified = [impl.Gap {reason = "Android の上で動くことは、ここでは確かめていない。Gasho.Android の CI のエミュレーターと実機で確かめる（4rtofl/Gasho.Epic#1768）。"}]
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
    scope = [ref.component("core"), ref.component("protocol"), ref.component("primitives"), ref.component("ui_kit"), ref.component("library"), ref.component("ui")]
}

ael.Constraint("builds_for_wasm32") {
    title = "wasm32 でも組める"
    category = "platform"
    statement = "Gasho Canary（feature canary）は、wasm32-unknown-unknown でも、警告なしで組める。"
    description = "CI の Wasm（.github/workflows/wasm.yml）が確かめる。必須のチェックには入れていない（4rtofl/Gasho.Epic#1661、4rtofl/Gasho.GPUI#828）。"
    scope = [ref.component("core"), ref.component("protocol"), ref.component("primitives"), ref.component("ui_kit"), ref.component("library"), ref.component("ui")]
}

ael.Constraint("builds_for_android") {
    title = "Android 向けでも組める"
    category = "platform"
    statement = "Gasho Canary（feature canary）のライブラリは、aarch64-linux-android でも、警告なしで組める。"
    description = "CI の Android（.github/workflows/android.yml）が確かめる。必須のチェックには入れていない（4rtofl/Gasho.Epic#1767、4rtofl/Gasho.GPUI#902）。"
    scope = [ref.component("core"), ref.component("protocol"), ref.component("primitives"), ref.component("ui_kit"), ref.component("library"), ref.component("ui")]
}

ael.Invariant("android_asks_the_shell") {
    title = "Android では殻に頼む"
    category = "consistency"
    statement = "Android では、通知は殻の渡したホストを 1 つにつき 1 回呼んで出し、設定は同じホストを通して保存し、保存した中身をそのまま読み直す。"
    scope = [ref.component("android_host"), ref.component("local_config"), ref.component("platform")]
}

impl.Bind(ref.invariant("android_asks_the_shell")) {
    unverified = [impl.Gap {reason = "試験は Linux などの上で、Android の分かれ目のモジュールを直に呼ぶ。Android 向けのビルドがそのモジュールを選ぶことは、CI の Android（.github/workflows/android.yml）で組めることだけで確かめる。"}]
}

ael.Invariant("starts_only_with_a_known_host") {
    title = "知らない約束のページでは始めない"
    category = "safety"
    statement = "gashoHost の version がアプリの知らない番号のとき、アプリは始めずに、理由を failed で伝える。"
    scope = [ref.component("web_host")]
}

impl.Bind(ref.invariant("starts_only_with_a_known_host")) {
    unverified = [impl.Gap {reason = "cargo の試験では確かめられない（wasm32 だけのコード）。CI の Chromium で、scripts/check-web.ts の version が、failed に理由が渡り、画面が描かれないことを確かめる。"}]
}

ael.Invariant("stop_when_unauthorized") {
    title = "認められなければ止まる"
    category = "security"
    statement = "gasho-hub がトークンを認めないとき、/ws/client の接続はつなぎ直さずに Unauthorized を知らせて止まる。"
    description = "close 4401 と、ハンドシェイクの 401 の 2 つ。ほかの切れ方では、間隔を延ばしながらつなぎ直す。"
    scope = [ref.component("hub_client")]
}

impl.Bind(ref.invariant("stop_when_unauthorized")) {
    unverified = [impl.Gap {reason = "画面が Unauthorized を受けて登録の画面に戻ることは、ライブラリの試験では確かめていない。"}]
}

ael.Invariant("no_stale_commands_after_reconnect") {
    title = "切れた接続の送りものを捨てる"
    category = "consistency"
    statement = "切れた接続に積んだ入力や許可は、次の接続では送らず、つながっていないあいだの send は失敗する。"
    scope = [ref.component("hub_client")]
}

ael.Invariant("well_known_asked_once") {
    title = "well-known は 1 回だけ"
    category = "liveness"
    statement = "覚えた URL が gasho-hub として答えないとき、/.well-known/gasho-hub をたどるのは 1 回だけで、互いを指す先で回り続けない。"
    scope = [ref.component("hub_client")]
}

ael.Invariant("config_readable_only_by_the_user") {
    title = "設定は本人だけが読める"
    category = "security"
    statement = "トークンを入れた設定ファイルは、Unix では本人だけが読み書きでき、作ったフォルダーも本人だけが開ける。"
    description = "ファイルは 0600、アプリが作るフォルダーは 0700。すでにあるフォルダーの権限は変えない。"
    scope = [ref.component("local_config")]
}

impl.Bind(ref.invariant("config_readable_only_by_the_user")) {
    unverified = [impl.Gap {reason = "Windows（%APPDATA%）では、ファイルの権限を変えず、試験も無い。wasm32 では、ページの gashoHost に渡すまでで、しまい方はホスト（Gasho.iOS）が守る。Android でも、殻（Gasho.Android）に渡すまでで、しまい方は殻が守る（docs/android-host.md）。"}]
}

ael.Invariant("only_hub_client_speaks_http") {
    title = "HTTP の crate は接続だけが使う"
    category = "consistency"
    statement = "HTTP・WebSocket の crate（ureq・tungstenite など）を使うのは gasho-hub との接続の component だけにする。"
    description = "ライブラリの中と ui・ui_kit・protocol は forbids で確かめる。"
    scope = [ref.component("hub_client"), ref.component("ui"), ref.component("ui_kit"), ref.component("protocol")]
}

impl.Bind(ref.invariant("only_hub_client_speaks_http")) {
    unverified = [
        impl.Gap {reason = "試験ではなく forbids の import の検査だけで確かめる。wasm32 の通信（ページの gashoHost の http と webSocket）は crate ではないので、この検査に掛からない。"}
    ]
}
