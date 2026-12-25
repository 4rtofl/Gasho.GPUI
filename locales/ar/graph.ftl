# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = مخطط الفروع
graph-branches-not-kept = تعذّر حفظ حالة قائمة الفروع (مفتوحة أو مطوية). { $error }

## The folder as it is now, under the title

# In place of the name of the branch.
graph-detached = ليس على فرع محدد (detached HEAD)
# { $time }: a time of day.
graph-read-at = تم التحميل في { $time }
# { $changes }: the ones of the next three there are.
graph-changes = تغييرات غير مودَعة: { $changes }
graph-staged = { $count } مجهّزة للإيداع
graph-unstaged = { $count } غير مجهّزة
graph-untracked = { $count } غير متتبَّعة
graph-no-changes = لا توجد تغييرات غير مودَعة

## Branches

graph-branches = الفروع ({ $count })
# Beside the name of the branch.
graph-checked-out = الحالي
graph-open-on-github = فتح على GitHub
# At the right of a branch, how it stands to its upstream. { $upstream }: a branch, such as origin/main.
graph-no-upstream = بلا upstream
graph-upstream-gone = حُذف الـ upstream
graph-upstream-gone-tip = حُذف { $upstream }
graph-in-sync = متزامن
graph-in-sync-tip = مطابق لـ { $upstream }
graph-ahead = { $count ->
    [one] إيداع واحد لم يُدفع بعد إلى { $upstream }
    [two] إيداعان لم يُدفعا بعد إلى { $upstream }
    [few] { $count } إيداعات لم تُدفع بعد إلى { $upstream }
    [many] { $count } إيداعًا لم يُدفع بعد إلى { $upstream }
   *[other] { $count } إيداع لم يُدفع بعد إلى { $upstream }
}
graph-behind = { $count ->
    [one] إيداع واحد في { $upstream } لم يُسحب بعد
    [two] إيداعان في { $upstream } لم يُسحبا بعد
    [few] { $count } إيداعات في { $upstream } لم تُسحب بعد
    [many] { $count } إيداعًا في { $upstream } لم يُسحب بعد
   *[other] { $count } إيداع في { $upstream } لم يُسحب بعد
}

## Commits

graph-commits = الإيداعات
graph-no-commits = لا توجد إيداعات بعد.
graph-truncated = { $count ->
    [one] يُعرض أحدث إيداع فقط.
    [two] يُعرض أحدث إيداعين فقط.
    [few] يُعرض أحدث { $count } إيداعات فقط.
    [many] يُعرض أحدث { $count } إيداعًا فقط.
   *[other] يُعرض أحدث { $count } إيداع فقط.
}
graph-open-commit = فتح الإيداع على GitHub
# Tooltips of the names beside a commit. { $name }: a branch or a tag. { $upstream }: a branch, such as origin/main.
graph-head-detached = { "\u200F" }HEAD (ليس على فرع محدد)
graph-ref-checked-out = { $name } (الفرع الحالي)
graph-ref-synced = { $name }. على نفس إيداع { $upstream }
graph-ref-checked-out-synced = { $name } (الفرع الحالي). على نفس إيداع { $upstream }
graph-ref-remote = { $name } (بعيد)
graph-ref-tag = الوسم { $name }
