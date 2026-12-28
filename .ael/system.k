# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

# Gasho.GPUI の作り：ライブラリの crate `gasho-gpui`（src/。窓を描く画面 src/ui/ も入る）、それを始めるバイナリ
# （src/main.rs）、Just Chat の型の crate（plugins/just-chat）、配る道具。決めた理由は reasoning.k に、守ることは intent.k にある。

import ael
import ael.impl
import ael.ref

# ライブラリ（src/lib.rs から下。画面は下の ui）。窓を開かずに tests/ の試験から使える。

ael.Component("library") {
    title = "アプリのライブラリ"
    statement = "gasho-hub とのやりとり、画面に出す状態、設定の保存、画面に依らない計算を、窓を開かずに試せる形で持つ。"
    description = "Cargo の package `gasho-gpui` のライブラリ（src/lib.rs）。画面（component.ui）も同じ crate に入るが、ここの外に分けて置き、ほかの crate と同じく `gasho_gpui::…` で使う（lib.rs の `extern crate self as gasho_gpui`）。"
    satisfies = [ref.requirement("work_with_sessions")]
}

impl.Bind(ref.component("library")) {
    owns = [impl.glob("src/lib.rs", purpose = "モジュールを並べるだけの crate の根")]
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

ael.Component("hub_client") {
    title = "gasho-hub との接続"
    statement = "gasho-hub の /api/ への HTTP と /ws/client の WebSocket を、画面のスレッドと別のところで送り受けする。"
    description = "src/hub.rs が HTTP（pair・me・logout・メディアの取得）、src/session.rs が画面の手順（接続・再接続・pair・logout）、src/ws.rs と src/ws/ が /ws/client につなぎ続けるもの。送り方は、デスクトップと Android（src/http/native.rs・src/ws/native.rs）が http_stack とスレッド、wasm32（src/http/web.rs・src/ws/web.rs）がページの gashoHost とページのタスク（docs/web-host.md）。wasm32 のつなぎ直しは、src/ws/link.rs が時刻と出来事だけで決める。"
    parent = ref.component("library")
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
    ]
    forbids = [
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("connection_on_its_own_thread")]}
    ]
}

impl.Bind(ref.component("hub_client")) {
    owns = [
        impl.glob("src/http.rs")
        impl.glob("src/http/**")
        impl.glob("src/hub.rs")
        impl.glob("src/session.rs")
        impl.glob("src/ws.rs")
        impl.glob("src/ws/**")
    ]
}

ael.Component("local_config") {
    title = "設定ファイル"
    statement = "端末のトークンと画面の覚えておく値を、アプリごとの設定ファイルに保存し、次に開いたときに読み直す。"
    description = "保存先は GASHO_GPUI_CONFIG、なければ OS ごとの設定のフォルダーの gasho/ の下の、Gasho は gpui.json、Gasho Canary は gpui-canary.json（src/config.rs）。Gasho Canary は、自分のファイルが無ければ Gasho のものを 1 度だけ写して始める（docs/canary.md）。wasm32 では、同じ JSON をページの gashoHost に渡して保存する（src/config/page.rs）。Android では、殻が渡したホストに渡して保存する（src/config/android.rs）。"
    parent = ref.component("library")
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
    owns = [impl.glob("src/config.rs"), impl.glob("src/config/**")]
}

ael.Component("edition") {
    title = "どちらのアプリか"
    statement = "このビルドが Gasho か Gasho Canary かで決まる、名前・ID・アイコン・設定のファイル名を、定数として一か所に持つ。"
    description = "cargo の feature `canary` で選ぶ（src/edition.rs。4rtofl/Gasho.Epic#1016、docs/canary.md）。ライブラリのほかのファイルを使わない。local_config と platform が読むので、platform を使う screen_state には入れず、分けて置く。ui は `gasho_gpui::edition` で読む（component.library_crate）。trial の機能を持つかは src/trial.rs（component.screen_state）が答える。"
    parent = ref.component("library")
}

impl.Bind(ref.component("edition")) {
    owns = [impl.glob("src/edition.rs")]
}

ael.Component("screen_state") {
    title = "画面に出す状態"
    statement = "gasho-hub から届いたメッセージを当てて、マシン・セッション・会話・ホームの各カードに出す状態を組み立てる。"
    description = "src/state.rs が /ws/client の型（手で書いた HubToClient・ClientToHub）と、それを当てる状態を持つ。ほかのファイルは、その状態から各画面の値を求める。src/trial.rs と src/trial/ は、trial の機能を持つか（Gasho Canary だけが持つ。docs/canary.md）を答える。"
    parent = ref.component("library")
    satisfies = [ref.requirement("work_with_sessions")]
    uses = [
        ael.Use(ref.component("pure_logic")) {purpose = "Markdown・gasho-ui のブロック・パレットの照合などの計算を使う。"}
        ael.Use(ref.component("platform")) {purpose = "時刻の UTC からのずれを使う。"}
        ael.Use(ref.component("just_chat_crate")) {purpose = "Just Chat のプラグインの型を読む。"}
        ael.Use(ref.component("digits")) {purpose = "ホームのカードと PR のカードの数を、桁を区切って書く。"}
        ael.Use(ref.component("texts")) {purpose = "src/trial/ が、選べる言語の並びを、言語の型で持つ。"}
        ael.Use(ref.component("app_parts")) {purpose = "Gasho Canary の trial の口（src/trial/）が、プラグインの app の部分と、画面の場所・サイドバーの一覧を聞く。"}
    ]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("state_without_io")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("state_without_io")]}
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("state_without_io")]}
    ]
}

impl.Bind(ref.component("screen_state")) {
    owns = [
        impl.glob("src/attachment.rs")
        impl.glob("src/automation.rs")
        impl.glob("src/bulk_update.rs")
        impl.glob("src/chat_availability.rs")
        impl.glob("src/cloneable.rs")
        impl.glob("src/dashboard.rs")
        impl.glob("src/devices_cards.rs")
        impl.glob("src/github_refs.rs")
        impl.glob("src/graph_layout.rs")
        impl.glob("src/launch.rs")
        impl.glob("src/model.rs")
        impl.glob("src/outside.rs")
        impl.glob("src/pending.rs")
        impl.glob("src/plugin.rs")
        impl.glob("src/plugin_call.rs")
        impl.glob("src/plugin_drafts.rs")
        impl.glob("src/question.rs")
        impl.glob("src/question_bubbles.rs")
        impl.glob("src/reply_turns.rs")
        impl.glob("src/schedule.rs")
        impl.glob("src/senju.rs")
        impl.glob("src/sidebar_items.rs")
        impl.glob("src/slash.rs")
        impl.glob("src/state.rs")
        impl.glob("src/terminal.rs")
        impl.glob("src/transcript_group.rs")
        impl.glob("src/trial.rs")
        impl.glob("src/trial/**")
        impl.glob("src/turns.rs")
        impl.glob("src/usage.rs")
        impl.glob("src/work_steps.rs")
        impl.glob("src/working.rs")
        impl.glob("src/working/**")
        impl.glob("src/worktree.rs")
        impl.glob("src/worktree/**")
    ]
}

ael.Component("pure_logic") {
    title = "画面に依らない計算"
    statement = "gasho-web の lib の関数と同じ答えを返す計算を、状態・通信・gpui に依らない関数として持つ。"
    description = "Markdown の読み（markdown.rs・md_looks.rs）、gasho-ui のブロックの検査（reply_visual）、パレットの照合、絵文字の候補、フォルダーの名前、画像の拡大、送った入力の履歴、API の接続の検査など。"
    parent = ref.component("library")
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
        impl.glob("src/api_account.rs")
        impl.glob("src/emoji.rs")
        impl.glob("src/file_text.rs")
        impl.glob("src/folders.rs")
        impl.glob("src/markdown.rs")
        impl.glob("src/markdown/**")
        impl.glob("src/md_looks.rs")
        impl.glob("src/palette.rs")
        impl.glob("src/prompt_history.rs")
        impl.glob("src/reply_image.rs")
        impl.glob("src/reply_visual.rs")
        impl.glob("src/reply_visual/**")
    ]
}

ael.Component("digits") {
    title = "数の桁の区切り"
    statement = "数を、3 桁ごとにコンマで区切って書く。"
    description = "gasho-web の toLocaleString と同じ書き方。画面の文の訳（component.texts）と画面に出す状態（component.screen_state）の両方が使うので、アプリのほかの部分を使わない 1 つの部品にして、2 つが互いに依存しないようにする。"
    parent = ref.component("pure_logic")
}

impl.Bind(ref.component("digits")) {
    owns = [impl.glob("src/digits.rs")]
}

ael.Component("image_view") {
    title = "画像の拡大と移動"
    statement = "ファイルパネルの画像の置き場所・ホイールとドラッグでの拡大と移動・同じフォルダーの画像の行き来を求める。"
    description = "gasho-web の lib/image-preview（Image Preview プラグイン 1.1.0、4rtofl/Gasho.Epic#222）の写し。pure_logic の禁止を受け継ぐが、今は src/state.rs の DirEntry を読んでいる（.ael/changes/image_view_reads_dir_entry.k）。"
    parent = ref.component("pure_logic")
}

impl.Bind(ref.component("image_view")) {
    owns = [impl.glob("src/image_view.rs")]
}

ael.Component("ui_support") {
    title = "画面の部品の計算"
    statement = "gasho-web と同じ動きの曲線と、入力欄の編集を、gpui の型に合わせて窓を開かずに試せる形で持つ。"
    description = "src/motion.rs はイージングとばね、src/text_edit.rs は IME が話す UTF-16 の位置での編集。"
    parent = ref.component("library")
    uses = [
        ael.Use(ref.component("gpui")) {purpose = "Animation のイージングと EntityInputHandler の型に合わせる。"}
        ael.Use(ref.component("pure_logic")) {purpose = "ファイルの文字の表し方を使う。"}
    ]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("connection_on_its_own_thread")]}
    ]
}

impl.Bind(ref.component("ui_support")) {
    owns = [impl.glob("src/motion.rs"), impl.glob("src/text_edit.rs")]
}

ael.Component("texts") {
    title = "画面の文の訳"
    statement = "画面の文を、使っている言語の訳のファイルから引く。その言語の訳が無い文は、英語で返す。"
    description = "src/i18n.rs と、言語ごとの Fluent のファイル locales/<言語のタグ>/<画面>.ftl（4rtofl/Gasho.Epic#1286）。"
    parent = ref.component("library")
    uses = [ael.Use(ref.component("digits")) {purpose = "文に入れる数の桁を区切る。"}]
}

impl.Bind(ref.component("texts")) {
    owns = [impl.glob("src/i18n.rs"), impl.glob("locales/**")]
}

ael.Component("platform") {
    title = "OS とのつなぎ"
    statement = "アイコン・バッジ・通知・動きを減らす設定・時刻のずれを、macOS・Linux・Windows と、wasm32 のページのそれぞれの仕組みで扱う。"
    description = "Android では、通知（src/notify/android.rs）とバッジを、殻が渡したホストに頼む。アイコン（src/app_icon.rs）は、wasm32 と Android では組まない。"
    parent = ref.component("library")
    uses = [
        ael.Use(ref.component("screen_state")) {purpose = "通知の中身と日付の計算を使う。"}
        ael.Use(ref.component("local_config")) {purpose = "通知の設定を読む。"}
        ael.Use(ref.component("gpui")) {purpose = "バッジを描くときに窓の型を使う。"}
        ael.Use(ref.component("web_host")) {purpose = "wasm32 で、通知とバッジをページに頼む。"}
        ael.Use(ref.component("android_host")) {purpose = "Android で、通知とバッジを殻に頼む。"}
        ael.Use(ref.component("edition")) {purpose = "アイコンとデスクトップのエントリー、通知に出すアプリの名前・ID・絵を読む。"}
    ]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("connection_on_its_own_thread")]}
    ]
}

impl.Bind(ref.component("platform")) {
    owns = [
        impl.glob("src/app_badge.rs")
        impl.glob("src/app_icon.rs")
        impl.glob("src/local_time.rs")
        impl.glob("src/notify.rs")
        impl.glob("src/notify/**")
        impl.glob("src/reduced_motion.rs")
    ]
}

ael.Component("self_update") {
    title = "アプリの自己更新"
    statement = "自分の新しいリリースを調べ、落として確かめ、今のアプリと置き換え、起動しなければ前の版に戻す。"
    description = "手順と約束は docs/self-update.md（4rtofl/Gasho.Epic#998）。画面の帯は ui が持つ。wasm32 と Android では組まない（プログラムは、表示するアプリが運ぶ）。"
    parent = ref.component("library")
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
    owns = [impl.glob("src/self_update.rs"), impl.glob("src/self_update/**")]
}

ael.Component("web_host") {
    title = "ページとの約束事"
    statement = "wasm32 のアプリが、通信・設定の保存・ファイル・通知・バッジを、ページの `globalThis.gashoHost` に頼む入口を持つ。"
    description = "約束の正は docs/web-host.md（4rtofl/Gasho.GPUI#828）。ホストは Gasho.iOS のアプリが持つ。src/web_host.rs は wasm32 のときだけ組む。"
    parent = ref.component("library")
    satisfies = [ref.requirement("runs_in_a_page")]
    preserves = [ref.invariant("starts_only_with_a_known_host")]
    forbids = [
        ael.Forbid(ref.component("hub_client")) {per = [ref.decision("page_does_the_io")]}
        ael.Forbid(ref.component("http_stack")) {per = [ref.decision("page_does_the_io")]}
        ael.Forbid(ref.component("gpui")) {per = [ref.decision("page_does_the_io")]}
    ]
}

impl.Bind(ref.component("web_host")) {
    owns = [impl.glob("src/web_host.rs")]
}

ael.Component("android_host") {
    title = "Android の殻との約束事"
    statement = "Android のアプリの殻（Gasho.Android）が渡すホストに、端末の名前・設定の保存・通知・バッジを頼む入口を持つ。"
    description = "約束の正は docs/android-host.md（4rtofl/Gasho.GPUI#902）。gpui-mobile にも JNI にも依らない。Android のほかでは、試験のときだけ組む。"
    parent = ref.component("library")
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
    owns = [impl.glob("src/android_host.rs"), impl.glob("src/android_host/**")]
}

ael.Component("app_parts") {
    title = "プラグインの app の部分と view の木"
    statement = "plugin API 2 のプラグインの app の部分（app.wasm）を wasmtime で動かし、app・daemon・hub の部分が返す view の木を読み、どの部分で描くかを選ぶ。"
    description = "Gasho Canary だけの trial の機能 wasm-plugins（4rtofl/Gasho.Epic#1177、docs/canary.md）。src/app_part.rs と src/app_part/ が app の部分を動かす host（gasho-wasm-host）、src/plugin_tree.rs と src/plugin_tree/ が revision 1 と 2 の木の読み方とタブ・開閉・打った文字の保ち方、src/unified_diff.rs が部品 diff の差分の読み方、src/plugin_views.rs が場所と部分の選び方、src/session_list.rs がサイドバーのセッションの一覧をプラグインの分け方で並べる計算、src/plugin_host.rs が plugin API 2.2 で足された、プラグインに伝えるこのアプリの様子・この端末に覚えるもの・木の画像の住所の計算。cargo の feature canary のときだけ組む。app の部分は、wasm32 と Android では組まない。"
    parent = ref.component("library")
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
        impl.glob("src/app_part.rs")
        impl.glob("src/app_part/**")
        impl.glob("src/plugin_tree.rs")
        impl.glob("src/plugin_tree/**")
        impl.glob("src/unified_diff.rs")
        impl.glob("src/plugin_views.rs")
        impl.glob("src/plugin_host.rs")
        impl.glob("src/session_list.rs")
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
    description = "wasm32-wasip3 向けに scripts/wasm-probe.ts が組み、tests/app_part.rs と CI の wasm-check が動かす。"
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
        ael.Use(ref.component("gpui")) {purpose = "窓を開いて描く。"}
        ael.Use(ref.component("just_chat_crate")) {purpose = "組み込みの Chat の型と、プラグインの ID・対応する API を読む。"}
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

ael.Component("just_chat") {
    title = "Just Chat の型"
    statement = "Just Chat のプラグインの名前と状態の型を、アプリから切り離した crate として持つ。"
    description = "Cargo の package `gasho-gpui-just-chat`（plugins/just-chat）。機能 `just-chat` で入る。"
    forbids = [
        ael.Forbid(ref.component("library")) {per = [ref.decision("just_chat_crate_apart")]}
        ael.Forbid(ref.component("ui")) {per = [ref.decision("just_chat_crate_apart")]}
    ]
}

impl.Bind(ref.component("just_chat")) {
    owns = [impl.glob("plugins/just-chat/**")]
}

ael.Component("just_chat_crate") {
    title = "Just Chat の crate の名前"
    statement = "package 名 gasho-gpui-just-chat で名指しする import を、ディレクトリ just-chat の component に結ぶための外の component。"
    parent = ref.component("just_chat")
    external = True
}

impl.Bind(ref.component("just_chat_crate")) {
    packages = ["gasho_gpui_just_chat"]
}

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
    compatibility = "/api/health の protocol が hub::PROTOCOLS（今は 1）の範囲にある gasho-hub を使う。型は gasho-web の packages/protocol を手で写す。"
}
