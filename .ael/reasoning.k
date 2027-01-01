# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

# 今の作りを決めた理由（Decision）と、確かめていない前提（Assumption）。

import ael
import ael.ref

ael.Decision("hub_only_connection") {
    title = "gasho-hub に直接つなぐ"
    statement = "アプリは gasho-web と同じく gasho-hub の /api/ と /ws/client に直接つなぎ、端末は登録コードで pair する。"
    description = "4rtofl/Gasho.Epic#4 で決め、4rtofl/Gasho.GPUI#1 に Org の合意とともに書いた（2026-12-07）。"
    rationale = "gasho-web と同じ登録とトークンを使えば、端末の管理とログアウトが一か所で済み、gasho-daemon の口を外に開かずに済む。"
    governs = [ref.component("hub_client"), ref.component("ui"), ref.interface("hub_api")]
    motivated_by = [ref.constraint("hub_only"), ref.requirement("pair_and_stay_connected")]
    rejected_alternatives = {
        connect_daemon_directly = "gasho-daemon をマシンの外に開くことになり、端末の登録と取り消しを gasho-hub と別に持つことになる。"
    }
}

ael.Decision("handwritten_protocol_types") {
    title = "protocol の型を手で写す"
    statement = "/ws/client の HubToClient・ClientToHub は、gasho-web の packages/protocol を写し、crate gasho-gpui-protocol（crates/protocol）に手で書く。core が元の名前のまま再輸出する。"
    description = "4rtofl/Gasho.GPUI#1・#2 で決めた。置き場を crates/protocol にすることは、4rtofl/Gasho.Epic#2028 で決めた（2026-12-30）。4rtofl/Gasho.GPUI#1095 で crate を足し、#1096・#1097 で core から型を移した。リポジトリをまたぐ共有の型の置き場は 4rtofl/Gasho.Epic#2037、共有の型への置き換えは 4rtofl/Gasho.GPUI#2 で扱う。"
    rationale = "使える protocol の crate がまだ無い。Gasho.Daemon の仮の gasho-protocol は gasho-daemon との間の型しかなく、HubToClient・ClientToHub を持たない。"
    governs = [ref.component("protocol"), ref.component("screen_state"), ref.interface("hub_api")]
    motivated_by = [ref.requirement("work_with_sessions")]
    rejected_alternatives = {
        use_daemon_protocol_crate = "Gasho.Daemon の gasho-protocol には、このアプリが使う HubToClient・ClientToHub が無い。"
    }
}

ael.Decision("connection_on_its_own_thread") {
    title = "接続は画面と別のスレッドで"
    statement = "/ws/client の接続は、デスクトップでは専用のスレッドで動き、届いたものをイベントとして画面に渡し、gpui を知らない。"
    description = "4rtofl/Gasho.GPUI#19（PR #20）で、ws::Client を専用スレッドとチャネルで作った。画面は cx.spawn でイベントを受け、接続はタスクと一緒に捨てる。"
    rationale = "つなぎ直し・ping・送るものの待ち行列を、窓を開かない試験（crates/core/tests/suite/ws.rs）で、間隔を短くして確かめられる。画面の都合で接続が止まらない。"
    governs = [ref.component("hub_client"), ref.component("ui_support"), ref.component("platform"), ref.component("badge")]
    motivated_by = [ref.requirement("pair_and_stay_connected"), ref.invariant("no_stale_commands_after_reconnect")]
    rejected_alternatives = {
        connect_in_gpui_executor = "接続の試験に窓と gpui の実行器が要り、画面の遅れがつなぎ直しや pong の待ちに響く。"
    }
}

ael.Decision("page_does_the_io") {
    title = "wasm32 の入出力はページに頼む"
    statement = "wasm32 のアプリは、通信・保存・通知を自分でせず、ページの gashoHost に頼む。つなぎ直しは、別のスレッドではなくページのタスクで動かし、いつつなぐか・何を捨てるかは、時刻と出来事だけで決める Link（crates/core/src/ws/link.rs）に分ける。"
    description = "4rtofl/Gasho.Epic#1661、4rtofl/Gasho.GPUI#828。約束の正は docs/web-host.md。"
    rationale = "ページの JavaScript は Cookie のヘッダーを付けられず、オリジンも gasho-hub と違うので、gasho-hub の Origin の確かめを緩めないと直にはつなげない。スレッドは、安定版の Rust では wasm32 で使えない。Link を分けたので、つなぎ直しの決まりは、デスクトップの cargo test で確かめられる。"
    governs = [ref.component("web_host"), ref.component("hub_client"), ref.component("local_config"), ref.component("platform"), ref.component("badge")]
    motivated_by = [ref.requirement("runs_in_a_page"), ref.invariant("no_stale_commands_after_reconnect")]
    rejected_alternatives = {
        fetch_and_websocket_of_the_page = "gasho-hub に Cookie を送れず、Origin の確かめも緩めることになる。"
        threads_with_shared_memory = "nightly の Rust と、cross-origin isolated なページが要る。"
    }
}

ael.Decision("screens_in_the_library") {
    title = "画面をライブラリに入れる"
    statement = "画面（src/ui）をライブラリの crate のモジュールにし、gpui の Application を受け取って始める入口（src/app.rs の run）と、デスクトップの Gasho Canary が起動のときに呼ぶものだけを公開する。バイナリは、それを呼ぶだけにする。"
    description = "4rtofl/Gasho.Epic#1767、4rtofl/Gasho.GPUI#902。画面のファイルは動かさず、画面の中の `gasho_gpui::…` の書き方も変えない（src/gasho_gpui.rs の `extern crate self as gasho_gpui`）。画面を小さな crate に分けることは、4rtofl/Gasho.Epic#1322 で決める。"
    rationale = "Android のアプリは cdylib の android_main から画面を始めるので、バイナリの中の画面を呼べない。1 つのコードを使えば、デスクトップ・iPhone・Android の表示に差が出ない。"
    governs = [ref.component("ui"), ref.component("library")]
    motivated_by = [ref.requirement("runs_in_an_android_app")]
    rejected_alternatives = {
        a_crate_of_the_screens = "画面を別の crate に移すと約 16 万行のファイルが動き、core の分離（4rtofl/Gasho.Epic#1729）や、開いている PR とぶつかる。"
        screens_written_again_for_android = "Gasho.Mobile の画面のように、デスクトップに追いつけない。"
    }
}

ael.Decision("android_shell_keeps_and_tells") {
    title = "Android の保存と通知は殻に頼む"
    statement = "Android では、端末の名前・設定の保存・通知・バッジを、殻が渡す Rust の trait（android_host::Host）に頼む。通信はデスクトップと同じものを使い、ライブラリは gpui-mobile にも JNI にも依らない。"
    description = "4rtofl/Gasho.Epic#1767、4rtofl/Gasho.GPUI#902。約束の正は docs/android-host.md。"
    rationale = "設定の置き場と通知は、Android では Context と許可が要り、アプリの殻しか扱えない。trait にすれば、偽のホストを渡して、デスクトップの cargo test で確かめられ、殻の作りを変えてもライブラリは変わらない。"
    governs = [ref.component("android_host"), ref.component("local_config"), ref.component("platform")]
    motivated_by = [ref.requirement("runs_in_an_android_app"), ref.invariant("android_asks_the_shell")]
    rejected_alternatives = {
        jni_in_the_library = "ライブラリが Android の Activity と gpui-mobile の版に結び付き、デスクトップの CI で確かめられない。"
        the_desktop_s_ways = "notify-rust は Android では D-Bus の側が選ばれて動かず、設定の置き場も、デスクトップのフォルダーの決まりでは決まらない。"
    }
}

ael.Decision("state_without_io") {
    title = "状態は通信をしない"
    statement = "画面に出す状態と設定は、届いたメッセージを当てて値を求めるだけで、自分では gasho-hub と通信しない。"
    description = "4rtofl/Gasho.GPUI#19・#21（PR #20・#22）から、state.rs の Machines::apply・Transcript::apply_page のように、JSON を当てる形で作ってきた。Epic の Issue で決めたものではなく、今のコードと試験の形から書いた。理由は Epic の PR のレビューで確かめる。"
    rationale = "crates/core/tests/suite/state.rs などが、ソケットも窓も使わずに JSON を当てて状態を確かめられる。通信は hub_client の一か所に集まる。"
    governs = [ref.component("screen_state"), ref.component("local_config")]
    motivated_by = [ref.requirement("work_with_sessions")]
    rejected_alternatives = {
        state_sends_its_own_requests = "状態の試験に gasho-hub の偽物が要り、通信の失敗とつなぎ直しの扱いが散らばる。"
    }
}

ael.Decision("pure_logic_apart") {
    title = "gasho-web と同じ計算を切り離す"
    statement = "gasho-web の lib の関数を写した計算は、状態・通信・OS・gpui に依らない関数として、画面に依らない crate の別のファイルに置く。"
    description = "1 つの Issue で決めたのではない。reply_visual（4rtofl/Gasho.Epic#647）、image_view（#222）、reply_image（#576）、api_account（#777）などが、gasho-web の lib/*.ts の写しとして同じ形をとってきた。理由は Epic の PR のレビューで確かめる。打った Markdown の見え方（component.typed_markdown）だけは、入力欄が core に依らずに使えるように、crates/primitives に置く（4rtofl/Gasho.Epic#1882）。"
    rationale = "gasho-web と同じ入力と答えを、crates/core/tests/ の試験でそのまま比べられる。画面や状態の作りを変えても、写しの答えは変わらない。"
    governs = [ref.component("pure_logic"), ref.component("typed_markdown")]
    motivated_by = [ref.requirement("same_answers_as_gasho_web")]
    rejected_alternatives = {
        compute_in_the_view = "画面の中で計算すると、答えを確かめるのに窓が要り、gasho-web の試験と比べにくい。"
    }
}

ael.Decision("just_chat_in_core") {
    title = "Just Chat の型を core に"
    statement = "Just Chat のプラグインの名前・API の版・状態の判断は、画面に依らない crate gasho-gpui-core のモジュール just_chat に置き、いつもアプリに入れる。"
    description = "4rtofl/Gasho.Epic#1865（2026-12-27）で決めた。別の crate gasho-gpui-just-chat（plugins/just-chat）に置いて機能 just-chat で入れる、4rtofl/Gasho.Epic#177（4rtofl/Gasho.GPUI PR #84）の決定 just_chat_crate_apart を取り下げたもの。"
    rationale = "189 行の crate のために、機能を切ったときの #[cfg] が src/ と crates/ の62 か所に要った。この保守の負担が、機能を切ってアプリから外せる利点を上回る。"
    governs = [ref.component("screen_state"), ref.component("ui")]
    motivated_by = [ref.requirement("work_with_sessions")]
    rejected_alternatives = {
        just_chat_crate_apart = "機能を切ったとき（--no-default-features）にアプリから外せるが、そのために画面のあちこちに #[cfg] の枝が要り、画面を変えるたびに両方の形を保つことになる。"
    }
}

ael.Decision("core_without_gpui") {
    title = "画面に依らない部分は gpui を知らない crate に"
    statement = "アプリの画面に依らない部分は、gpui・gpui_platform・egpui に依らない crate gasho-gpui-core（crates/core）に置く。gpui を使うものは、根の crate gasho-gpui に置く。"
    description = "4rtofl/Gasho.Epic#1729 で決めた。空の crate を足したのが 4rtofl/Gasho.GPUI#877、モジュールを動かしたのが 4rtofl/Gasho.GPUI#878、画面に依らない試験と偽の gasho-hub（component.test_support）を分けたのが 4rtofl/Gasho.GPUI#946。"
    rationale = "画面に依らない部分が画面と同じ package にあると、画面に依らない統合テストも 1 本ずつ gpui ごとリンクされ、試験のビルドが重くなる。core が gpui を 1 か所でも使うと、core の試験のすべてに gpui が戻る。"
    governs = [ref.component("core")]
    rejected_alternatives = {
        one_package = "画面に依らない試験も gpui ごとリンクされる。4rtofl/Gasho.Epic#1729 の計測（linux-x64）では、画面のものを除く試験のバイナリが 41 本・17.2 GiB あり、分けて試験もまとめると 9 本・2.4 GiB になった。"
    }
}

ael.Decision("protocol_below_core") {
    title = "通信の型は core も知らない crate に"
    statement = "gasho-hub とやりとりする JSON の型と、その読み書きだけを、core・画面の crate・gpui・通信の crate に依らない crate gasho-gpui-protocol（crates/protocol）に置く。業務の判定と画面に出す文は core に残す。"
    description = "4rtofl/Gasho.Epic#2028 で決め、4rtofl/Gasho.GPUI#1095 で crate を足した。feature canary は core から渡し、食い違うと crates/core/src/lib.rs がコンパイルで落ちる。"
    rationale = "通信の形と、それを当てて求める状態を分けておけば、共有の型（4rtofl/Gasho.GPUI#2）に替えるときに、替える所が 1 つの crate に収まる。"
    governs = [ref.component("protocol")]
    rejected_alternatives = {
        types_beside_the_state = "state.rs のように、型と、それを当てる状態を同じファイルに置くと、どこまでが通信の約束かが読み取れず、共有の型に替える範囲も決めにくい。"
    }
}

ael.Decision("primitives_below_core") {
    title = "画面の部品の土台は core も知らない crate に"
    statement = "動きの曲線（motion）、入力欄の編集（text_edit）、打った Markdown の見え方（md_looks）は、gasho-gpui-core に依らない crate gasho-gpui-primitives（crates/primitives）に置き、根の crate が元の名前のまま再輸出する。"
    description = "4rtofl/Gasho.Epic#1867 で決め、4rtofl/Gasho.GPUI#957 で動かした。md_looks は、入力欄を ui_kit に移すために 4rtofl/Gasho.GPUI#984 で core から動かした（4rtofl/Gasho.Epic#1882）。"
    rationale = "画面の部品の crate（ui-kit）を分ける前に、部品が使う土台を、アプリの状態や通信を知らない、いちばん下の層として独立させる。"
    governs = [ref.component("primitives")]
    rejected_alternatives = {
        newlines_from_core = "改行をそろえる関数を core の file_text から使うと、数行のために、通信と状態を持つ core のすべてに依ることになる。同じ小さな関数を text_edit に持つ。"
    }
}

ael.Decision("ui_kit_without_core") {
    title = "画面の見た目の土台は core を知らない crate に"
    statement = "テーマ・字体・アイコン・基本の動き（theme・fonts・icons・anim）と、入力欄（input・md_input）、Markdown の表示と文字の選択（markdown_view・rich_text・text_picks）、キーで回る部品の枠とスクロールバーと説明の吹き出し（tab_stops・focus_ring・scrollbar・tooltip）、ダイアログの枠と確認ダイアログとその出方（modal・confirm・enter）、画面の下の通知と画面の中の知らせ（toast・inline_notice）、指で使う端末でのふるまい（touch）は、gasho-gpui-core にも画面にも依らない crate gasho-gpui-ui-kit（crates/ui-kit）に置き、ui が元の名前のまま再輸出する。core や画面の要るものは ui に残し、ui_kit には値を渡す。"
    description = "4rtofl/Gasho.Epic#1876 で決め、4rtofl/Gasho.GPUI#973 で動かした。ui に残したのは、プラグインのテーマの読み（src/ui/theme/plugins.rs）、組み込みのテーマ（src/ui/theme/builtin.rs）、ツールチップを出すコマンドの行（src/ui/theme/command_line.rs）、OS の「動きを減らす」の読み（src/ui/anim/reduced_motion.rs）、使う言語の読む向きと画面の文（src/ui/reading.rs が渡す）。入力欄と、入力欄が使う touch は 4rtofl/Gasho.GPUI#984 で動かし（4rtofl/Gasho.Epic#1882）、端末の見分け（src/ui/touch/device.rs）と、メッセージの入力欄の高さとボタンの行（src/ui/touch/prompt.rs・row.rs）を ui に残した。Markdown の表示と、それが使う部品は 4rtofl/Gasho.GPUI#985 で動かし（4rtofl/Gasho.Epic#1882）、読んだ Markdown を表示の値に変えるところと返信だけのもの（src/ui/markdown_view/shown.rs）、会話のどこで文字を選べるか（src/ui/conversation_pick.rs）、画面ごとの Tab の順（src/ui/tab_stops.rs）を ui に残した。ダイアログの部品は 4rtofl/Gasho.GPUI#1001 で作り（4rtofl/Gasho.Epic#1888）、画面のダイアログの枠は 4rtofl/Gasho.GPUI#1130・4rtofl/Gasho.GPUI#1131 で置き換えた（4rtofl/Gasho.Epic#2036）。ダイアログの中身（src/ui/dialogs.rs）と、コマンドパレットの見た目のもの（src/ui/clone_palette.rs）は ui に残した。キーで選ぶ一覧の表示は 4rtofl/Gasho.GPUI#1002 で作った（4rtofl/Gasho.Epic#1888）が、画面の 4 つの一覧（コマンドパレット、clone するリポジトリのパレット、入力欄の「/」と「:」の候補）は選択の動きだけを 4rtofl/Gasho.GPUI#1129 で core の SelectableList に置き換えて表示は egpui の部品のまま ui に残した（4rtofl/Gasho.Epic#2036）ため、未使用だった ui-kit 側の selectable_list は 4rtofl/Gasho.GPUI#1172 で削除した。通知の表示は 4rtofl/Gasho.GPUI#1003 で作り（4rtofl/Gasho.Epic#1888）、プラグインの通知と画面の中の案内は 4rtofl/Gasho.GPUI#1128 で置き換えた（4rtofl/Gasho.Epic#2036）。形の違うもの（src/ui/undo_toast.rs など）は ui に残した。通知の列の期限と上限（4rtofl/Gasho.GPUI#983 の NoticeQueue）も、一覧の強調の動きと同じわけで core に置いたまま、画面が値と出来事でつなぐ。"
    rationale = "どの画面も使う見た目を、アプリの状態や通信を知らない層として独立させ、画面と別に組めるようにする。"
    governs = [ref.component("ui_kit")]
    rejected_alternatives = {
        reads_plugins_and_os_itself = "ui_kit が、使うテーマ・言語や OS の設定を core から自分で読むと、見た目の土台が、通信と状態を持つ core のすべてに依ることになる。"
        list_state_in_primitives = "一覧の強調の動き（4rtofl/Gasho.GPUI#981 の SelectableList）を、ui_kit から使えるように primitives に移すと、primitives を使わない core（core_without_gpui）から使えなくなる。core に置いたまま、画面が値と出来事でつなぐ。"
    }
}

ael.Decision("crate_names_by_package") {
    title = "crate の名前の回り道"
    statement = "package 名がディレクトリ名と違う crate には、package 名を packages に持つ外の子の component を置き、forbids は親を指す。"
    description = "AEL v0.3.0 は、ワークスペースの crate の名前を Cargo.toml の package 名でなくディレクトリ名から引く。gasho_gpui_core（crates/core）・gasho_gpui_protocol（crates/protocol）・gasho_gpui_primitives（crates/primitives）・gasho_gpui_ui_kit（crates/ui-kit）と、バイナリから使う gasho_gpui（根の crate）への use は外の crate の import になり、中の component の forbids に当たらない。0xff-ai/ael#138。4rtofl/Gasho.Epic#1200 で 4 つの Rust のリポジトリに揃えた。"
    rationale = "子の外の component への依存も、親の子孫への依存として arch/forbidden-dep で落ちる。forbids を親に向けたままにしておけば、AEL が直ったときに子を消すだけで済む。"
    governs = [ref.component("library_crate"), ref.component("core_crate"), ref.component("protocol_crate"), ref.component("primitives_crate"), ref.component("ui_kit_crate")]
    assumes = [ref.assumption("ael_reads_directory_names")]
}

ael.Assumption("ael_reads_directory_names") {
    title = "AEL がディレクトリ名を引く"
    statement = "AEL v0.3.0 は、Rust のワークスペースの crate の名前を Cargo.toml でなくディレクトリ名から引く。"
    description = "AEL が Cargo の package 名を読むようになったら（0xff-ai/ael#138。main では #149 で直り、まだリリースに入っていない）、library_crate・core_crate・protocol_crate・primitives_crate・ui_kit_crate を外す。"
    if_broken = "AEL が package 名を読むようになると、外の子の component と中の component の両方に同じ import が結ばれ、回り道が要らなくなる。"
}

ael.Decision("self_update_reads_releases") {
    title = "自分のリリースだけは配布元から読む"
    statement = "アプリの自己更新は、gasho-hub を通さず、配布元（gasho.4rtofl.org/gpui）から自分のリリースの manifest.json とアーカイブを読む。端末のトークンは送らず、読むのは hub.rs の Releases だけにする。"
    description = "4rtofl/Gasho.Epic#998 で決めた。constraint.hub_only が決めている、gasho-hub と gasho-daemon へのつなぎ方は変えない。"
    rationale = "gasho-hub につながらないときや、gasho-hub とアプリの版が合わないときにも更新できる。gasho-hub がアプリのファイルを中継する口を持たずに済む。窓を知らない形にして、壊れた版からの戻しを、窓を開かない試験（tests/self_update.rs）で確かめる。"
    governs = [ref.component("self_update"), ref.component("hub_client")]
    motivated_by = [ref.constraint("three_platforms")]
    rejected_alternatives = {
        through_the_hub = "gasho-hub がアプリのリリースを中継する口が要り、つながらないときに更新できない。"
    }
}

ael.Decision("setup_by_the_machines_ssh") {
    title = "サーバーセットアップは、この機械の ssh で行う"
    statement = "初めて開いたときのサーバーセットアップだけは、この機械の ssh でマシンにつなぎ、配布元の install.sh を動かして gasho-hub と gasho-daemon を入れる。SSH の接続先は gasho-hub に送らず、パスワードは引数・環境変数・ファイルに置かない。入れたあとのやりとりは、いつもどおり gasho-hub を通す。"
    description = "SSH の接続先をアプリの中にだけ残すこと、パスワードを保存しないことは、4rtofl/Gasho.Epic#2166 で決めた。ssh を動かす形は 4rtofl/Gasho.GPUI#1236 の実装で選んだ。constraint.hub_only が決めている、gasho-hub と gasho-daemon へのつなぎ方は変えない。"
    rationale = "gasho-hub がまだ無いので、gasho-hub を通しては入れられない。利用者の ssh を使えば、鍵・ssh-agent・~/.ssh/config がそのまま効く。窓と HTTP を知らない形にして、偽の ssh で確かめる（crates/core/tests/server_setup.rs）。"
    governs = [ref.component("server_setup"), ref.component("ui")]
    motivated_by = [ref.requirement("pair_and_stay_connected")]
    rejected_alternatives = {
        ssh_library = "SSH の実装をアプリに入れると、利用者の鍵と設定の読み方を作り直すことになり、暗号の部品の更新も抱える。"
        password_in_environment = "環境変数や引数のパスワードは、同じ機械のほかのプロセスから見える。"
    }
}
