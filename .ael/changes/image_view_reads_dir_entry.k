# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

# 今のコードが破っている境界（4rtofl/Gasho.Epic#1200 の初稿で見つけた）。直したら、このファイルを消す。

import ael.change
import ael.ref

change.Change("image_view_reads_dir_entry") {
    title = "画像の拡大が状態の型を読む"
    statement = "crates/core/src/image_view.rs は、画面に依らない計算でありながら、crates/core/src/state.rs のファイル一覧の型 DirEntry を import している。"
    rationale = "pure_logic は状態に依らない決まり（decision.pure_logic_apart）だが、初稿ではコードを直さないので、image_view のファイルに限って禁止を見送る。"
    motivated_by = [ref.decision("pure_logic_apart")]
    waivers = [
        change.Waiver {
            rule = "arch/forbidden-dep"
            scope = [ref.component("image_view")]
            reason = "crates/core/src/image_view.rs:12 が crate::state::DirEntry を import している。直し方：DirEntry を protocol の型の置き場所（今は crates/core/src/state.rs。4rtofl/Gasho.Hub#1 の crate ができたらそちら）から pure_logic も読める所へ移すか、image_view が名前と種類だけを受け取る形にする。直したら、この Change と component.image_view を消し、crates/core/src/image_view.rs を pure_logic に戻す。"
        }
    ]
}
