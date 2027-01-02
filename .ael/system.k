# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

# Gasho.GPUI の作り：画面に依らない crate `gasho-gpui-core`（crates/core）、その下の、通信の型の crate
# `gasho-gpui-protocol`（crates/protocol）、画面の部品の土台の crate
# `gasho-gpui-primitives`（crates/primitives）、画面の見た目の土台の crate `gasho-gpui-ui-kit`（crates/ui-kit）、core と primitives を再輸出し、gpui の要るモジュールと画面（src/ui/）を足す
# ライブラリの crate `gasho-gpui`（src/）、それを始めるバイナリ（src/main.rs）、
# 配る道具。決めた理由は reasoning.k に、守ることは intent.k にある。

import ael
import ael.impl
import ael.ref

# ライブラリ（src/gasho_gpui.rs から下。画面は下の ui）。窓を開かずに crates/core/tests/ と tests/ の試験から使える。

ael.Component("library") {
    title = "アプリのライブラリ"
    statement = "画面に依らない crate（component.core）と、画面の部品の土台の crate（component.primitives）を元の名前のまま再輸出し、gpui の要るモジュールを足して、画面と試験が使う 1 つのライブラリにする。"
    description = "Cargo の package `gasho-gpui` のライブラリ（src/gasho_gpui.rs）。画面（component.ui）も同じ crate に入るが、ここの外に分けて置き、ほかの crate と同じく `gasho_gpui::…` で使う（src/gasho_gpui.rs の `extern crate self as gasho_gpui`）。src/lib.rs の名前にしないわけは、Cargo.toml の [lib] に書いた。"
    uses = [
        ael.Use(ref.component("core_crate")) {purpose = "モジュールを再輸出する。feature canary が gasho-gpui-core と同じかを、組むときに確かめる。"}
        ael.Use(ref.component("primitives_crate")) {purpose = "motion・text_edit・md_looks を再輸出する。"}
    ]
}

impl.Bind(ref.component("library")) {
    owns = [impl.glob("src/gasho_gpui.rs", purpose = "モジュールを並べるだけの crate の根")]
}

ael.Component("library_crate") {
    title = "ライブラリの crate の名前"
    statement = "画面・バイナリと別の crate がライブラリを `gasho_gpui::…` で名指しする import を、ライブラリに結ぶための外の component。"
    parent = ref.component("library")
    external = True
}

impl.Bind(ref.component("library_crate")) {
    packages = ["gasho_gpui"]
}

ael.Component("core") {
    title = "画面に依らない crate"
    statement = "gasho-hub とのやりとり、画面に出す状態、設定の保存、画面に依らない計算を、gpui を知らない crate として、窓を開かずに試せる形で持つ。"
    description = "Cargo の package `gasho-gpui-core`（crates/core）。モジュールは、子の component が持つ。gpui の禁止は、子に受け継がれる。"
    satisfies = [ref.requirement("work_with_sessions")]
    uses = [ael.Use(ref.component("protocol_crate")) {purpose = "feature canary が gasho-gpui-protocol と同じかを、組むときに確かめる。"}]
    forbids = [
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("core_without_gpui")]}
        ael.Forbid(ref.component("primitives")) {per = [ref.decision("core_without_gpui")]}
        ael.Forbid(ref.component("ui_kit")) {per = [ref.decision("core_without_gpui")]}
    ]
}

# crates/core/** をまとめて持たせない。持ち主の無い新しいファイルが、bind/unowned-file で落ちなくなる。
impl.Bind(ref.component("core")) {
    owns = [impl.glob("crates/core/src/lib.rs", purpose = "モジュールを並べるだけの crate の根")]
}

ael.Component("core_crate") {
    title = "画面に依らない crate の名前"
    statement = "package 名 gasho-gpui-core で名指しする import を、ディレクトリ core の component に結ぶための外の component。"
    parent = ref.component("core")
    external = True
}

impl.Bind(ref.component("core_crate")) {
    packages = ["gasho_gpui_core"]
}

ael.Component("protocol") {
    title = "通信の型の crate"
    statement = "gasho-hub とやりとりする JSON の型と、その読み書きを、業務の判定も画面も通信のしかたも知らない crate として持つ。"
    description = "Cargo の package `gasho-gpui-protocol`（crates/protocol）。core が元の名前のまま再輸出する（decision.handwritten_protocol_types）。置くのは /ws/client の型で、/api/ の HTTP の答えの型（Health・Me など）は、それを読む crates/core/src/hub.rs（component.hub_client）にある。"
    consumes = [ref.interface("hub_api")]
    preserves = [ref.invariant("only_hub_client_speaks_http")]
    forbids = [
        ael.Forbid(ref.component("core")) {per = [ref.decision("protocol_below_core")]}
        ael.Forbid(ref.component("library")) {per = [ref.decision("protocol_below_core")]}
        ael.Forbid(ref.component("primitives")) {per = [ref.decision("protocol_below_core")]}
        ael.Forbid(ref.component("ui_kit")) {per = [ref.decision("protocol_below_core")]}
        ael.Forbid(ref.component("ui")) {per = [ref.decision("protocol_below_core")]}
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("protocol_below_core")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("protocol_below_core")]}
    ]
}

impl.Bind(ref.component("protocol")) {
    owns = [impl.glob("crates/protocol/src/**")]
}

ael.Component("protocol_crate") {
    title = "通信の型の crate の名前"
    statement = "package 名 gasho-gpui-protocol で名指しする import を、ディレクトリ protocol の component に結ぶための外の component。"
    parent = ref.component("protocol")
    external = True
}

impl.Bind(ref.component("protocol_crate")) {
    packages = ["gasho_gpui_protocol"]
}

ael.Component("primitives") {
    title = "画面の部品の土台の crate"
    statement = "動きの曲線や入力欄の編集のような、画面の部品の土台になる計算を、gasho-hub も画面の状態も知らない、いちばん下の層の crate として持つ。"
    description = "Cargo の package `gasho-gpui-primitives`（crates/primitives）。モジュールは、子の component が持つ。gpui は使ってよい。core の禁止は、子に受け継がれる。"
    forbids = [
        ael.Forbid(ref.component("core")) {per = [ref.decision("primitives_below_core")]}
        ael.Forbid(ref.component("library")) {per = [ref.decision("primitives_below_core")]}
        ael.Forbid(ref.component("ui_kit")) {per = [ref.decision("primitives_below_core")]}
        ael.Forbid(ref.component("ui")) {per = [ref.decision("primitives_below_core")]}
    ]
}

# core と同じく、crates/primitives/** をまとめて持たせない。
impl.Bind(ref.component("primitives")) {
    owns = [impl.glob("crates/primitives/src/lib.rs", purpose = "モジュールを並べるだけの crate の根")]
}

ael.Component("primitives_crate") {
    title = "画面の部品の土台の crate の名前"
    statement = "package 名 gasho-gpui-primitives で名指しする import を、ディレクトリ primitives の component に結ぶための外の component。"
    parent = ref.component("primitives")
    external = True
}

impl.Bind(ref.component("primitives_crate")) {
    packages = ["gasho_gpui_primitives"]
}

ael.Component("ui_kit") {
    title = "画面の見た目の土台の crate"
    statement = "gasho-web と同じ色・大きさ・影・字体・アイコンと、押す・重ねる・入れ替わるときの動きと、文字の入力欄と、Markdown の表示と、キーで回る部品と、ダイアログと、通知と、指で使う端末でのふるまいを、どの画面からも同じものとして使える、アプリの状態を知らない crate として持つ。"
    description = "Cargo の package `gasho-gpui-ui-kit`（crates/ui-kit）。ui が `theme`・`fonts`・`icons`・`anim`・`input`・`touch`・`markdown_view`・`rich_text`・`text_picks`・`tab_stops`・`focus_ring`・`scrollbar`・`tooltip`・`enter`・`modal`・`confirm`・`toast`・`inline_notice` の名前で使う。画面の下の通知も、出すものを値で受け取り、押されたボタンと、指されたこと・離れたことを使う側に伝えるだけで、期限と上限は持たない。Markdown は、ui が読んで、リンクの行き先と画像を決めた表示の値で受け取る（src/ui/markdown_view/shown.rs）。指で使う端末かどうかは、ui が調べて渡す（src/ui/touch/device.rs）。feature `test-support` は、描かれたものを試験が読む口で、dev-dependencies だけで入れる（scripts/stable-deps.test.ts が確かめる）。"
    uses = [
        ael.Use(ref.component("primitives_crate")) {purpose = "動きの曲線とばね、入力欄の編集と、打った Markdown の見え方を使う。"}
        ael.Use(ref.component("gpui")) {purpose = "描くものの型と、egpui の動く部品を使う。"}
    ]
    preserves = [ref.invariant("only_hub_client_speaks_http")]
    forbids = [
        ael.Forbid(ref.component("core")) {per = [ref.decision("ui_kit_without_core")]}
        ael.Forbid(ref.component("library")) {per = [ref.decision("ui_kit_without_core")]}
        ael.Forbid(ref.component("ui")) {per = [ref.decision("ui_kit_without_core")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("hub_only_connection")]}
    ]
}

impl.Bind(ref.component("ui_kit")) {
    owns = [impl.glob("crates/ui-kit/src/**")]
}

ael.Component("ui_kit_crate") {
    title = "画面の見た目の土台の crate の名前"
    statement = "package 名 gasho-gpui-ui-kit で名指しする import を、ディレクトリ ui-kit の component に結ぶための外の component。"
    parent = ref.component("ui_kit")
    external = True
}

impl.Bind(ref.component("ui_kit_crate")) {
    packages = ["gasho_gpui_ui_kit"]
}

ael.Component("test_support") {
    title = "試験の代役の gasho-hub"
    statement = "gasho-hub の代わりに 127.0.0.1 で答える HTTP と WebSocket のサーバーと、試験の一時フォルダーを、画面に依らない試験と画面の試験に同じものとして渡す。"
    description = "Cargo の package `gasho-gpui-test-support`（crates/test-support）。gasho-gpui と gasho-gpui-core の dev-dependencies だけに書き、アプリには入れない（scripts/stable-deps.test.ts が確かめる）。"
    uses = [ael.Use(ref.component("http_stack")) {purpose = "WebSocket のサーバーとして、つなぎに来たアプリの送るものを読む。"}]
    forbids = [
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("core_without_gpui")]}
    ]
}

impl.Bind(ref.component("test_support")) {
    owns = [impl.glob("crates/test-support/**")]
}

ael.Component("hub_client") {
    title = "gasho-hub との接続"
    statement = "gasho-hub の /api/ への HTTP と /ws/client の WebSocket を、画面のスレッドと別のところで送り受けする。"
    description = "crates/core/src/hub.rs が HTTP（pair・me・logout・メディアの取得）、crates/core/src/session.rs が画面の手順（接続・再接続・pair・logout）、crates/core/src/ws.rs と crates/core/src/ws/ が /ws/client につなぎ続けるもの。送り方は、デスクトップと Android（crates/core/src/http/native.rs・crates/core/src/ws/native.rs）が http_stack とスレッド、wasm32（crates/core/src/http/web.rs・crates/core/src/ws/web.rs）がページの gashoHost とページのタスク（docs/web-host.md）。wasm32 のつなぎ直しは、crates/core/src/ws/link.rs が時刻と出来事だけで決める。"
    parent = ref.component("core")
    consumes = [ref.interface("hub_api")]
    satisfies = [ref.requirement("pair_and_stay_connected")]
    preserves = [
        ref.invariant("stop_when_unauthorized")
        ref.invariant("no_stale_commands_after_reconnect")
        ref.invariant("well_known_asked_once")
        ref.invariant("only_hub_client_speaks_http")
    ]
    uses = [
        ael.Use(ref.component("local_config")) {purpose = "登録した端末（Device）と保存先を読む。"}
        ael.Use(ref.component("screen_state")) {purpose = "/ws/client の HubToClient・ClientToHub の型で読み書きする。"}
        ael.Use(ref.component("http_stack")) {purpose = "デスクトップで、HTTP・WebSocket・TLS で gasho-hub とやりとりする。"}
        ael.Use(ref.component("web_host")) {purpose = "wasm32 で、HTTP と WebSocket をページに頼む。"}
        ael.Use(ref.component("daemon_socket")) {purpose = "gasho-daemon の直接の通り道につなぐ。"}
        ael.Use(ref.component("run_log")) {purpose = "端末のトークンを、実行ログで隠すものに足す。つながったことと切れた理由を、実行ログに書く。"}
    ]
    forbids = [
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("connection_on_its_own_thread")]}
    ]
}

impl.Bind(ref.component("hub_client")) {
    owns = [
        impl.glob("crates/core/src/auth_session.rs", purpose = "認証の寿命と世代。前の認証の応答を捨てる")
        impl.glob("crates/core/src/connection_controller.rs", purpose = "接続のライフサイクルの状態機械と、gasho-hub の場所を答える口（HubEndpointProvider）")
        impl.glob("crates/core/src/direct.rs", purpose = "gasho-daemon の直接の通り道（Unix ソケット。Windows は名前付きパイプ）を探し、HTTP と /ws/client をそこへ通す。Gasho Canary だけ")
        impl.glob("crates/core/src/direct/**", purpose = "直接の通り道を、TCP のソケットと同じように待つ")
        impl.glob("crates/core/src/no_direct.rs", purpose = "直接の通り道が無いとき（Gasho・Android・wasm32）の、同じ口")
        impl.glob("crates/core/src/http.rs")
        impl.glob("crates/core/src/http/**")
        impl.glob("crates/core/src/hub.rs")
        impl.glob("crates/core/src/session.rs")
        impl.glob("crates/core/src/ws.rs")
        impl.glob("crates/core/src/ws/**")
    ]
}

ael.Component("daemon_socket") {
    title = "gasho-daemon のソケット"
    statement = "同じマシンの gasho-daemon の直接の通り道（macOS と Linux は Unix ソケット、Windows は名前付きパイプ）に、持ち主がこの利用者のときだけつなぐ。"
    description = "Gasho Canary だけが持つ。つなぐだけで、その上で何をやりとりするかは知らない。やりとりする component.hub_client と、通り道が開いたかを見る component.server_setup の両方が使うので、分けて置き、2 つが互いに依存しないようにする。"
    parent = ref.component("core")
}

impl.Bind(ref.component("daemon_socket")) {
    owns = [impl.glob("crates/core/src/daemon_socket.rs"), impl.glob("crates/core/src/daemon_socket/**")]
}

ael.Component("local_config") {
    title = "設定ファイル"
    statement = "端末のトークンと画面の覚えておく値を、アプリごとの設定ファイルに保存し、次に開いたときに読み直す。"
    description = "保存先は GASHO_GPUI_CONFIG、なければ OS ごとの設定のフォルダーの gasho/ の下の、Gasho は gpui.json、Gasho Canary は gpui-canary.json（crates/core/src/config.rs）。Gasho Canary は、自分のファイルが無ければ Gasho のものを 1 度だけ写して始める（docs/canary.md）。wasm32 では、同じ JSON をページの gashoHost に渡して保存する（crates/core/src/config/page.rs）。Android では、殻が渡したホストに渡して保存する（crates/core/src/config/android.rs）。"
    parent = ref.component("core")
    preserves = [ref.invariant("config_readable_only_by_the_user")]
    uses = [
        ael.Use(ref.component("screen_state")) {purpose = "サイドバーや外のセッションの覚えておく形を、状態の型で書く。"}
        ael.Use(ref.component("platform")) {purpose = "通知の設定の型を使う。"}
        ael.Use(ref.component("web_host")) {purpose = "wasm32 で、設定をページから読み、ページに保存を頼む。"}
        ael.Use(ref.component("android_host")) {purpose = "Android で、設定を殻から読み、殻に保存を頼む。"}
        ael.Use(ref.component("edition")) {purpose = "設定のファイル名と、最初に写すもう片方のアプリのファイル名を読む。"}
    ]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("state_without_io")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("state_without_io")]}
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("state_without_io")]}
    ]
}

impl.Bind(ref.component("local_config")) {
    owns = [impl.glob("crates/core/src/config.rs"), impl.glob("crates/core/src/config/**")]
}

ael.Component("edition") {
    title = "どちらのアプリか"
    statement = "このビルドが Gasho か Gasho Canary かで決まる、名前・ID・アイコン・設定のファイル名を、定数として一か所に持つ。"
    description = "cargo の feature `canary` で選ぶ（crates/core/src/edition.rs。4rtofl/Gasho.Epic#1016、docs/canary.md）。ライブラリのほかのファイルを使わない。local_config と platform が読むので、platform を使う screen_state には入れず、分けて置く。ui は `gasho_gpui::edition` で読む（component.library_crate）。trial の機能を持つかは crates/core/src/trial.rs（component.screen_state）が答える。"
    parent = ref.component("core")
}

impl.Bind(ref.component("edition")) {
    owns = [impl.glob("crates/core/src/edition.rs")]
}

ael.Component("screen_state") {
    title = "画面に出す状態"
    statement = "gasho-hub から届いたメッセージを当てて、マシン・セッション・会話・ホームの各カードに出す状態を組み立てる。"
    description = "crates/core/src/state.rs が、/ws/client の型（crates/protocol の HubToClient・ClientToHub）を元の名前のまま再輸出し、それを当てる状態を持つ。ほかのファイルは、その状態から各画面の値を求める。crates/core/src/just_chat.rs は、組み込みの Chat が使うプラグイン just-chat の名前・API の版・会話の状態の判断を持つ（decision.just_chat_in_core）。crates/core/src/trial.rs と crates/core/src/trial/ は、trial の機能を持つか（Gasho Canary だけが持つ。docs/canary.md）を答える。"
    parent = ref.component("core")
    satisfies = [ref.requirement("work_with_sessions")]
    uses = [
        ael.Use(ref.component("protocol_crate")) {purpose = "gasho-hub とやりとりする JSON の型を読み、元の名前のまま再輸出する。"}
        ael.Use(ref.component("pure_logic")) {purpose = "Markdown・gasho-ui のブロック・パレットの照合などの計算を使う。"}
        ael.Use(ref.component("platform")) {purpose = "時刻の UTC からのずれを使う。"}
        ael.Use(ref.component("digits")) {purpose = "ホームのカードと PR のカードの数を、桁を区切って書く。"}
        ael.Use(ref.component("texts")) {purpose = "crates/core/src/trial/ が、選べる言語の並びを、言語の型で持つ。"}
        ael.Use(ref.component("app_parts")) {purpose = "Gasho Canary の trial の口（crates/core/src/trial/）が、プラグインの app の部分と、画面の場所・サイドバーの一覧を聞く。"}
    ]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("state_without_io")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("state_without_io")]}
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("state_without_io")]}
    ]
}

impl.Bind(ref.component("screen_state")) {
    owns = [
        impl.glob("crates/core/src/attachment.rs")
        impl.glob("crates/core/src/automation.rs")
        impl.glob("crates/core/src/browser.rs")
        impl.glob("crates/core/src/browser/**")
        impl.glob("crates/core/src/bulk_update.rs")
        impl.glob("crates/core/src/chat_availability.rs")
        impl.glob("crates/core/src/cloneable.rs")
        impl.glob("crates/core/src/dashboard.rs")
        impl.glob("crates/core/src/devices_cards.rs")
        impl.glob("crates/core/src/file_editor.rs")
        impl.glob("crates/core/src/file_router.rs")
        impl.glob("crates/core/src/github_refs.rs")
        impl.glob("crates/core/src/graph_layout.rs")
        impl.glob("crates/core/src/home_ui_state.rs")
        impl.glob("crates/core/src/just_chat.rs")
        impl.glob("crates/core/src/launch.rs")
        impl.glob("crates/core/src/media_controller.rs")
        impl.glob("crates/core/src/model.rs")
        impl.glob("crates/core/src/outside.rs")
        impl.glob("crates/core/src/pending.rs")
        impl.glob("crates/core/src/plugin.rs")
        impl.glob("crates/core/src/plugin_call.rs")
        impl.glob("crates/core/src/plugin_drafts.rs")
        impl.glob("crates/core/src/question.rs")
        impl.glob("crates/core/src/question_bubbles.rs")
        impl.glob("crates/core/src/reply_turns.rs")
        impl.glob("crates/core/src/schedule.rs")
        impl.glob("crates/core/src/senju.rs")
        impl.glob("crates/core/src/session_ui_state.rs")
        impl.glob("crates/core/src/sidebar_items.rs")
        impl.glob("crates/core/src/sidebar_ui_state.rs")
        impl.glob("crates/core/src/slash.rs")
        impl.glob("crates/core/src/state.rs")
        impl.glob("crates/core/src/store.rs")
        impl.glob("crates/core/src/store/**")
        impl.glob("crates/core/src/terminal.rs")
        impl.glob("crates/core/src/terminal_controller.rs")
        impl.glob("crates/core/src/transcript_group.rs")
        impl.glob("crates/core/src/trial.rs")
        impl.glob("crates/core/src/trial/**")
        impl.glob("crates/core/src/turns.rs")
        impl.glob("crates/core/src/usage.rs")
        impl.glob("crates/core/src/work_steps.rs")
        impl.glob("crates/core/src/working.rs")
        impl.glob("crates/core/src/working/**")
        impl.glob("crates/core/src/worktree.rs")
        impl.glob("crates/core/src/worktree/**")
    ]
}

ael.Component("pure_logic") {
    title = "画面に依らない計算"
    statement = "gasho-web の lib の関数と同じ答えを返す計算を、状態・通信・gpui に依らない関数として持つ。"
    description = "Markdown の読み（markdown.rs）、gasho-ui のブロックの検査（reply_visual）、パレットの照合、絵文字の候補、フォルダーの名前、画像の拡大、送った入力の履歴、API の接続の検査、版の読み方と比べ方（version.rs）、暦と時刻の計算（calendar.rs）、base64 など。"
    parent = ref.component("core")
    satisfies = [ref.requirement("same_answers_as_gasho_web")]
    forbids = [
        ael.Forbid(ref.component("screen_state")) {per = [ref.decision("pure_logic_apart")]}
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("pure_logic_apart")]}
        ael.Forbid(ref.component("local_config")) {per = [ref.decision("pure_logic_apart")]}
        ael.Forbid(ref.component("platform")) {per = [ref.decision("pure_logic_apart")]}
        ael.Forbid(ref.component("ui_support")) {per = [ref.decision("pure_logic_apart")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("pure_logic_apart")]}
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("pure_logic_apart")]}
    ]
}

impl.Bind(ref.component("pure_logic")) {
    owns = [
        impl.glob("crates/core/src/api_account.rs")
        impl.glob("crates/core/src/base64.rs")
        impl.glob("crates/core/src/calendar.rs")
        impl.glob("crates/core/src/emoji.rs")
        impl.glob("crates/core/src/file_text.rs")
        impl.glob("crates/core/src/folders.rs")
        impl.glob("crates/core/src/markdown.rs")
        impl.glob("crates/core/src/markdown/**")
        impl.glob("crates/core/src/notice_queue.rs")
        impl.glob("crates/core/src/palette.rs")
        impl.glob("crates/core/src/prompt_history.rs")
        impl.glob("crates/core/src/reply_image.rs")
        impl.glob("crates/core/src/reply_visual.rs")
        impl.glob("crates/core/src/reply_visual/**")
        impl.glob("crates/core/src/selectable_list.rs")
        impl.glob("crates/core/src/triangles.rs")
        impl.glob("crates/core/src/triangles/**")
        impl.glob("crates/core/src/version.rs")
    ]
}

ael.Component("digits") {
    title = "数の桁の区切り"
    statement = "数を、3 桁ごとにコンマで区切って書く。"
    description = "gasho-web の toLocaleString と同じ書き方。画面の文の訳（component.texts）と画面に出す状態（component.screen_state）の両方が使うので、アプリのほかの部分を使わない 1 つの部品にして、2 つが互いに依存しないようにする。"
    parent = ref.component("pure_logic")
}

impl.Bind(ref.component("digits")) {
    owns = [impl.glob("crates/core/src/digits.rs")]
}

ael.Component("image_view") {
    title = "画像の拡大と移動"
    statement = "ファイルパネルの画像の置き場所・ホイールとドラッグでの拡大と移動・同じフォルダーの画像の行き来を求める。"
    description = "gasho-web の lib/image-preview（Image Preview プラグイン 1.1.0、4rtofl/Gasho.Epic#222）の写し。pure_logic の禁止を受け継ぐが、今は crates/core/src/state.rs が再輸出する DirEntry を読んでいる（.ael/changes/image_view_reads_dir_entry.k）。"
    parent = ref.component("pure_logic")
}

impl.Bind(ref.component("image_view")) {
    owns = [impl.glob("crates/core/src/image_view.rs")]
}

ael.Component("ui_support") {
    title = "画面の部品の計算"
    statement = "gasho-web と同じ動きの曲線と、入力欄の編集を、gpui の型に合わせて窓を開かずに試せる形で持つ。"
    description = "crates/primitives/src/motion.rs はイージングとばね、crates/primitives/src/text_edit.rs は IME が話す UTF-16 の位置での編集。"
    parent = ref.component("primitives")
    uses = [ael.Use(ref.component("gpui")) {purpose = "Animation のイージングと EntityInputHandler の型に合わせる。"}]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("connection_on_its_own_thread")]}
    ]
}

impl.Bind(ref.component("ui_support")) {
    owns = [impl.glob("crates/primitives/src/motion.rs"), impl.glob("crates/primitives/src/text_edit.rs")]
}

ael.Component("texts") {
    title = "画面の文の訳"
    statement = "画面の文を、使っている言語の訳のファイルから引く。その言語の訳が無い文は、英語で返す。"
    description = "crates/core/src/i18n.rs と、言語ごとの Fluent のファイル locales/<言語のタグ>/<画面>.ftl（4rtofl/Gasho.Epic#1286）。"
    parent = ref.component("core")
    uses = [ael.Use(ref.component("digits")) {purpose = "文に入れる数の桁を区切る。"}]
}

impl.Bind(ref.component("texts")) {
    owns = [impl.glob("crates/core/src/i18n.rs"), impl.glob("locales/**")]
}

ael.Component("typed_markdown") {
    title = "打った Markdown の見え方"
    statement = "メッセージの入力欄に打った Markdown の、隠す印と飾る所を、gasho-web と同じ答えで、gpui に依らない関数として求める。"
    description = "crates/primitives/src/md_looks.rs。gasho-web の lib/markdown-editor.ts の previewLooks の写し。"
    parent = ref.component("primitives")
    satisfies = [ref.requirement("same_answers_as_gasho_web")]
    forbids = [
        ael.Forbid(ref.component("ui_support")) {per = [ref.decision("pure_logic_apart")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("pure_logic_apart")]}
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("pure_logic_apart")]}
    ]
}

impl.Bind(ref.component("typed_markdown")) {
    owns = [impl.glob("crates/primitives/src/md_looks.rs")]
}

ael.Component("platform") {
    title = "OS とのつなぎ"
    statement = "アイコン・通知・動きを減らす設定・時刻のずれを、macOS・Linux・Windows と、wasm32 のページのそれぞれの仕組みで扱う。"
    description = "Android では、通知（crates/core/src/notify/android.rs）を、殻が渡したホストに頼む。アイコン（crates/core/src/app_icon.rs）は、wasm32 と Android では組まない。"
    parent = ref.component("core")
    uses = [
        ael.Use(ref.component("screen_state")) {purpose = "通知の中身を使う。"}
        ael.Use(ref.component("pure_logic")) {purpose = "UTC からのずれを当てた日付と時刻を計算する。"}
        ael.Use(ref.component("local_config")) {purpose = "通知の設定を読む。"}
        ael.Use(ref.component("web_host")) {purpose = "wasm32 で、通知をページに頼む。"}
        ael.Use(ref.component("android_host")) {purpose = "Android で、通知を殻に頼む。"}
        ael.Use(ref.component("edition")) {purpose = "アイコンとデスクトップのエントリー、通知に出すアプリの名前・ID・絵を読む。"}
    ]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("connection_on_its_own_thread")]}
    ]
}

impl.Bind(ref.component("platform")) {
    owns = [
        impl.glob("crates/core/src/app_icon.rs")
        impl.glob("crates/core/src/local_time.rs")
        impl.glob("crates/core/src/notify.rs")
        impl.glob("crates/core/src/notify/**")
        impl.glob("crates/core/src/reduced_motion.rs")
    ]
}

ael.Component("badge") {
    title = "アプリのアイコンのバッジ"
    statement = "確認待ちの数を、macOS・Linux・Windows と、wasm32 のページのそれぞれの仕組みで、アプリのアイコンに出す。"
    description = "バッジを描くのに gpui の型が要るので、OS とのつなぎ（component.platform）と分けて、根の crate に置く。"
    parent = ref.component("library")
    uses = [
        ael.Use(ref.component("gpui")) {purpose = "バッジを描くときに窓の型を使う。"}
        ael.Use(ref.component("web_host")) {purpose = "wasm32 で、バッジをページに頼む。"}
        ael.Use(ref.component("android_host")) {purpose = "Android で、バッジを殻に頼む。"}
    ]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("connection_on_its_own_thread")]}
    ]
}

impl.Bind(ref.component("badge")) {
    owns = [impl.glob("src/app_badge.rs")]
}

ael.Component("self_update") {
    title = "アプリの自己更新"
    statement = "自分の新しいリリースを調べ、落として確かめ、今のアプリと置き換え、起動しなければ前の版に戻す。"
    description = "手順と約束は docs/self-update.md（4rtofl/Gasho.Epic#998）。画面の帯は ui が持つ。wasm32 と Android では組まない（プログラムは、表示するアプリが運ぶ）。"
    parent = ref.component("core")
    uses = [
        ael.Use(ref.component("hub_client")) {purpose = "リリースを読んで落とす（hub.rs の Releases）。HTTP の crate は直に使わない。"}
        ael.Use(ref.component("platform")) {purpose = "利用者のデータのフォルダーの場所を聞く。"}
        ael.Use(ref.component("edition")) {purpose = "アプリの ID と、自分のリリースの場所とタグを読む。"}
    ]
    forbids = [
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("self_update_reads_releases")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("self_update_reads_releases")]}
    ]
}

impl.Bind(ref.component("self_update")) {
    owns = [impl.glob("crates/core/src/self_update.rs"), impl.glob("crates/core/src/self_update/**")]
}

ael.Component("server_setup") {
    title = "サーバーセットアップ"
    statement = "SSH でマシンにつなぎ、gasho-hub と gasho-daemon を入れて登録し、エージェントなどの導入の進み具合を持つ。クイックセットアップでは、ssh を使わず、このマシンの gasho-daemon を直接の通り道が開くところまで用意する。"
    description = "Gasho Canary だけが持つ（4rtofl/Gasho.Epic#2166）。この機械の ssh を動かし、ssh が聞くことは crates/core/src/server_setup/askpass.rs が自分のアプリで受ける。つないだマシンは、アプリの設定の隣のファイルにだけ残す。画面は ui（src/ui/trial/server_setup/）が持つ。設定の「端末」も、マシンを足すとき、足したマシンの gasho-daemon を起動し直すとき、ソフトを入れるときに使う（4rtofl/Gasho.Epic#2165）。クイックセットアップ（4rtofl/Gasho.Epic#2167）が gasho-daemon を用意する順番は crates/core/src/server_setup/this_machine.rs にあり、このマシンのコマンドとファイルだけを使う。入っている gasho-daemon はそのまま使い、登録済みなら何も変えない。wasm32 と Android では、ソフトの導入だけに使う。"
    parent = ref.component("core")
    uses = [
        ael.Use(ref.component("texts")) {purpose = "できなかったわけを、画面の文で返す。"}
        ael.Use(ref.component("screen_state")) {purpose = "gasho-daemon が言うソフトの状態の型（SetupTool）と、エージェントの ID を読む。"}
        ael.Use(ref.component("local_config")) {purpose = "つないだマシンの一覧を、利用者だけが読めるファイルに書く。"}
        ael.Use(ref.component("daemon_socket")) {purpose = "このマシンの gasho-daemon の直接の通り道が開いたかを見る。"}
    ]
    forbids = [
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("setup_by_the_machines_ssh")]}
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("setup_by_the_machines_ssh")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("setup_by_the_machines_ssh")]}
    ]
}

impl.Bind(ref.component("server_setup")) {
    owns = [impl.glob("crates/core/src/server_setup.rs"), impl.glob("crates/core/src/server_setup/**")]
}

ael.Component("web_host") {
    title = "ページとの約束事"
    statement = "wasm32 のアプリが、通信・設定の保存・ファイル・通知・バッジ・実行ログの保存を、ページの `globalThis.gashoHost` に頼む入口を持つ。"
    description = "約束の正は docs/web-host.md（4rtofl/Gasho.GPUI#828）。ホストは Gasho.iOS のアプリが持つ。crates/core/src/web_host.rs は wasm32 のときだけ組む。"
    parent = ref.component("core")
    satisfies = [ref.requirement("runs_in_a_page")]
    preserves = [ref.invariant("starts_only_with_a_known_host")]
    uses = [ael.Use(ref.component("run_log")) {purpose = "panic の場所と理由を、実行ログの行にする。"}]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("page_does_the_io")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("page_does_the_io")]}
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("page_does_the_io")]}
    ]
}

impl.Bind(ref.component("web_host")) {
    owns = [impl.glob("crates/core/src/web_host.rs")]
}

ael.Component("run_log") {
    title = "実行ログ"
    statement = "起動と終了・gasho-hub から切れた理由・panic・依存の crate の警告を、秘密を隠して 1 行ずつ残す。"
    description = "Gasho Canary だけが持つ（4rtofl/Gasho.GPUI#1257、docs/run-log.md）。デスクトップでは、Gasho.Daemon の crate gasho-log でファイルに書く（crates/core/src/runlog/files.rs）。wasm32 ではページに、Android では殻に渡す（crates/core/src/runlog/page.rs・crates/core/src/runlog/android.rs）。Gasho では、何もしない crates/core/src/runlog/none.rs を代わりに組む。会話・入力欄の文・返答の中身は、ここに渡さない。"
    parent = ref.component("core")
    uses = [
        ael.Use(ref.component("hub_client")) {purpose = "接続の出来事（ws::Event）から、つながったことと、プロトコルの版が合わないことを読む。"}
        ael.Use(ref.component("local_config")) {purpose = "設定ファイルを別の所に置いたときに、ログもその隣に置くために、その環境変数の名前を読む。"}
        ael.Use(ref.component("edition")) {purpose = "ログのフォルダーと行に出す、アプリの ID を読む。"}
        ael.Use(ref.component("web_host")) {purpose = "wasm32 で、行をページに渡す。"}
        ael.Use(ref.component("android_host")) {purpose = "Android で、行を殻に渡す。"}
    ]
}

impl.Bind(ref.component("run_log")) {
    owns = [impl.glob("crates/core/src/runlog.rs"), impl.glob("crates/core/src/runlog/**")]
}

ael.Component("android_host") {
    title = "Android の殻との約束事"
    statement = "Android のアプリの殻（Gasho.Android）が渡すホストに、端末の名前・設定の保存・通知・バッジ・実行ログの保存を頼む入口を持つ。"
    description = "約束の正は docs/android-host.md（4rtofl/Gasho.GPUI#902）。gpui-mobile にも JNI にも依らない。Android のほかでは、試験のときだけ組む。"
    parent = ref.component("core")
    satisfies = [ref.requirement("runs_in_an_android_app")]
    preserves = [ref.invariant("android_asks_the_shell")]
    uses = [
        ael.Use(ref.component("platform")) {purpose = "通知の中身（Notice）を渡す。試験で、通知を出す。"}
        ael.Use(ref.component("local_config")) {purpose = "試験で、設定を保存して読み直す。"}
    ]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("android_shell_keeps_and_tells")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("android_shell_keeps_and_tells")]}
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("android_shell_keeps_and_tells")]}
    ]
}

impl.Bind(ref.component("android_host")) {
    owns = [impl.glob("crates/core/src/android_host.rs"), impl.glob("crates/core/src/android_host/**")]
}

ael.Component("app_parts") {
    title = "プラグインの app の部分と view の木"
    statement = "plugin API 2 のプラグインの app の部分（app.wasm）を wasmtime で動かし、app・daemon・hub の部分が返す view の木を読み、どの部分で描くかを選ぶ。"
    description = "Gasho Canary だけの trial の機能 wasm-plugins（4rtofl/Gasho.Epic#1177、docs/canary.md）。crates/core/src/app_part.rs と crates/core/src/app_part/ が app の部分を動かす host（gasho-wasm-host）、crates/core/src/plugin_tree.rs と crates/core/src/plugin_tree/ が revision 1 と 2 の木の読み方とタブ・開閉・打った文字の保ち方、crates/core/src/unified_diff.rs が部品 diff の差分の読み方、crates/core/src/plugin_views.rs が場所と部分の選び方、crates/core/src/session_list.rs がサイドバーのセッションの一覧をプラグインの分け方で並べる計算、crates/core/src/plugin_host.rs が plugin API 2.2 で足された、プラグインに伝えるこのアプリの様子・この端末に覚えるもの・木の画像の住所の計算。cargo の feature canary のときだけ組む。app の部分は、wasm32 と Android では組まない。"
    parent = ref.component("core")
    uses = [
        ael.Use(ref.component("screen_state")) {purpose = "プラグインの情報と /ws/client の型（plugin.request・plugin.view.*）を使う。"}
        ael.Use(ref.component("platform")) {purpose = "木の時刻を、UTC からのずれで出す。"}
        ael.Use(ref.component("pure_logic")) {purpose = "picker の選択肢を、コマンドパレットと同じ比べ方で探す。"}
        ael.Use(ref.component("wasm_host")) {purpose = "app.wasm を wasmtime で動かし、木を確かめる。"}
        ael.Use(ref.component("local_config")) {purpose = "サイドバーのセッションの一覧で、この端末で並べ替えた順と閉じた見出しを当て、最後に出した一覧を待つために、設定ファイルに残すそれらの型（PluginList・ShownList）を使う。"}
    ]
    forbids = [
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("state_without_io")]}
    ]
}

impl.Bind(ref.component("app_parts")) {
    owns = [
        impl.glob("crates/core/src/app_part.rs")
        impl.glob("crates/core/src/app_part/**")
        impl.glob("crates/core/src/plugin_tree.rs")
        impl.glob("crates/core/src/plugin_tree/**")
        impl.glob("crates/core/src/unified_diff.rs")
        impl.glob("crates/core/src/plugin_views.rs")
        impl.glob("crates/core/src/plugin_host.rs")
        impl.glob("crates/core/src/session_list.rs")
    ]
}

ael.Component("wasm_host") {
    title = "WebAssembly の component の host"
    statement = "gasho-daemon が daemon の部分を動かすのと同じ wasmtime・WASI の囲い・上限・木の確かめを持つ外の crate（Gasho.Daemon の wasm-host）。"
    external = True
}

impl.Bind(ref.component("wasm_host")) {
    packages = ["gasho_wasm_host"]
}

ael.Component("wasm_probe") {
    title = "試験の app の部分"
    statement = "app-plugin の world で作る試験用の component（wasm-probe）として、app の部分の試験と、署名した macOS の版の確かめに使う。"
    description = "wasm32-wasip3 向けに scripts/wasm-probe.ts が組み、crates/core/tests/app_part.rs と CI の wasm-check が動かす。"
}

impl.Bind(ref.component("wasm_probe")) {
    owns = [impl.glob("wasm-probe/**")]
}

# 画面（src/ui/）と、それを始める所（src/app.rs と、バイナリの src/main.rs）。

ael.Component("ui") {
    title = "画面"
    statement = "gpui の窓に、ホーム・サイドバー・セッション・設定などの画面を描き、操作をライブラリの手順と送るメッセージに変える。"
    description = "ライブラリの crate の中のモジュール `ui`（src/ui/）。src/app.rs の `run` が、渡された gpui の Application で始める。Cargo のバイナリ `gasho-gpui`（src/main.rs）と、Android のアプリの殻が、それを呼ぶ。ライブラリのほかは `gasho_gpui::…` で使う。"
    satisfies = [
        ref.requirement("work_with_sessions")
        ref.requirement("same_answers_as_gasho_web")
        ref.requirement("runs_in_an_android_app")
    ]
    consumes = [ref.interface("hub_api")]
    uses = [
        ael.Use(ref.component("library_crate")) {purpose = "状態・接続・設定・計算と、アプリの名前・ID を `gasho_gpui::…` で使う。"}
        ael.Use(ref.component("ui_kit_crate")) {purpose = "テーマ・字体・アイコン・基本の動き・入力欄・Markdown の表示・キーで回る部品・スクロールバー・指で使う端末でのふるまいを、元の名前のまま使う。"}
        ael.Use(ref.component("gpui")) {purpose = "窓を開いて描く。"}
    ]
    preserves = [ref.invariant("only_hub_client_speaks_http")]
    forbids = [
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("hub_only_connection")]}
    ]
}

impl.Bind(ref.component("ui")) {
    owns = [impl.glob("src/app.rs"), impl.glob("src/main.rs"), impl.glob("src/ui/**")]
}

# ほかの crate とファイル。

ael.Component("terminal_test_plugin") {
    title = "ターミナルの試験用プラグイン"
    statement = "権限 terminal を持つ組み込みプラグインとして、セッションの画面からターミナルを開く試験に使う。"
}

impl.Bind(ref.component("terminal_test_plugin")) {
    owns = [impl.glob("plugins/gpui-terminal-test/**")]
}

ael.Component("release_tooling") {
    title = "ビルドと配る道具"
    statement = "Windows の exe へのアイコンと版の埋め込み、リリースのアーカイブ作り・署名・確かめ、wasm32 の組み立てと Chromium での確かめ、CI のキャッシュの片付けを行う。"
    description = "build.rs と scripts/ の Node.js の道具（試験は scripts/*.test.ts）。"
}

impl.Bind(ref.component("release_tooling")) {
    owns = [impl.glob("build.rs"), impl.glob("scripts/**")]
}

ael.Component("install_worker") {
    title = "入れる道具の Worker"
    statement = "https://gasho.4rtofl.org/gpui/ から、最新の版を入れる手順を返す Cloudflare の Worker を動かす。"
}

impl.Bind(ref.component("install_worker")) {
    owns = [impl.glob("infra/install/**")]
}

ael.Component("bench") {
    title = "速さの計測"
    statement = "ライブラリの重い計算の速さを、cargo の example として測る。"
    uses = [ael.Use(ref.component("library_crate")) {purpose = "計る計算を `gasho_gpui::…` で呼ぶ。"}]
}

impl.Bind(ref.component("bench")) {
    owns = [impl.glob("examples/**")]
}

# 外の crate。

ael.Component("gpui") {
    title = "GPUI"
    statement = "窓・描画・入力・非同期の実行を、macOS・Linux・Windows と wasm32 のページで同じ形で扱う UI の crate。"
    external = True
}

impl.Bind(ref.component("gpui")) {
    packages = ["gpui_platform", "gpui_platform_web", "egpui"]
}

ael.Component("http_stack") {
    title = "HTTP と WebSocket の crate"
    statement = "gasho-hub との HTTP・WebSocket・TLS と、ソケットの待ち合わせを受け持つ外の crate。"
    external = True
}

impl.Bind(ref.component("http_stack")) {
    packages = ["ureq", "tungstenite", "rustls", "webpki_roots", "polling"]
}

ael.Interface("hub_api") {
    title = "gasho-hub の API"
    mechanism = "wire"
    statement = "gasho-hub の /api/ の HTTP と /ws/client の WebSocket で、端末の登録とセッションの一覧・会話・操作をやりとりする。"
    description = "手で写した型は、crate gasho-gpui-protocol（component.protocol）に置く（decision.handwritten_protocol_types）。"
    compatibility = "/api/health の protocol が hub::PROTOCOLS（今は 1）の範囲にある gasho-hub を使う。型は gasho-web の packages/protocol を手で写す。"
}
