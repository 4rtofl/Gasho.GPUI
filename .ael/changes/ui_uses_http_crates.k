# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

# 今のコードが破っている境界（4rtofl/Gasho.Epic#1200 の初稿で見つけた）。直したら、このファイルを消す。

import ael.change
import ael.ref

change.Change("ui_uses_http_crates") {
    title = "画面が HTTP の crate を使う"
    statement = "画面の 3 つのファイルが、gasho-hub との接続の component を通さずに ureq・tungstenite の型を直に使っている。"
    rationale = "HTTP の crate を使うのは hub_client だけの決まり（invariant.only_hub_client_speaks_http）だが、初稿ではコードを直さないので、ui の禁止を見送る。AEL v0.3.0 は glob が重なったファイルを両方の component の持ち物にし、glob に除外の書き方も無いので、3 つのファイルだけを子に分けられない。scope は ui 全体になり、直すまで ui の中では http_stack の禁止が効かない。"
    motivated_by = [ref.invariant("only_hub_client_speaks_http"), ref.decision("hub_only_connection")]
    waivers = [
        change.Waiver {
            rule = "arch/forbidden-dep"
            scope = [ref.component("ui")]
            reason = "今の破れは 3 か所：src/ui/mod.rs の Root（agent と download_agent に ureq::Agent を持ち、同じファイルの run と logout も同じ型を使う）、src/ui/accounts.rs の login_steps と src/ui/dialogs/account_add.rs の opens（URL を tungstenite::http::Uri で読む）。直し方：Agent は hub の型で包んで持つ、URL は url の crate で読む。3 か所を直したら、この Change を消す。消すまで、ui の中で新しく足した HTTP の crate の import も落ちない。"
        }
    ]
}
