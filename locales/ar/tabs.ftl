# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] محادثة واحدة مفتوحة خارج Gasho
    [two] محادثتان مفتوحتان خارج Gasho
    [few] { $count } محادثات مفتوحة خارج Gasho
    [many] { $count } محادثة مفتوحة خارج Gasho
   *[other] { $count } محادثة مفتوحة خارج Gasho
}
tabs-outside-move = نقل إلى Gasho

## The tabs

tabs-header-hide = إخفاء الترويسة
tabs-header-show = إظهار الترويسة
tabs-launch = بدء جلسة جديدة في هذا الـ worktree
# On a tab's ×. The … is for the question asked first.
tabs-delete-asks = حذف…
# On a tab: the session, and the account it runs with.
tabs-session-of-account = { "\u200F" }{ $session } ({ $account })
tabs-account = الحساب: { $account }
tabs-background = { $count ->
    [one] مهمة واحدة تعمل في الخلفية
    [two] مهمتان تعملان في الخلفية
    [few] { $count } مهام تعمل في الخلفية
    [many] { $count } مهمة تعمل في الخلفية
   *[other] { $count } مهمة تعمل في الخلفية
}
tabs-order-not-saved = تعذّر حفظ ترتيب علامات التبويب. { $error }
tabs-not-pinned = تعذّر تثبيت علامة التبويب.
tabs-not-unpinned = تعذّر إلغاء تثبيت علامة التبويب.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = إعادة فتح محادثة سابقة
tabs-history = المحادثات السابقة
# { $agent }: Claude Code, Codex….
tabs-history-agent-account = حساب { $agent }
# Among the accounts to open them with: the one each conversation ran with.
tabs-history-own-account = الحساب الأصلي للمحادثة
tabs-history-loading = جارٍ التحميل…
tabs-history-untitled = (محادثة بلا عنوان)
tabs-history-empty = لا توجد محادثات سابقة يمكن إعادة فتحها.
# The button under what is told of a conversation opened again: opens its session.
tabs-history-open = فتح

## The header

# Back to the home.
tabs-home = الرئيسية
tabs-session-account = حساب هذه الجلسة (ليس الافتراضي)
# { $model }: the model asked for through an API key.
tabs-session-api = اتصال API لهذه الجلسة ({ $model })
# Of a session whose account is not the default, after where it is.
tabs-header-account = الحساب: { $account }
tabs-files = الملفات
tabs-files-tip = فتح الملفات في مجلد هذه الجلسة
# { $ago }: how long ago, such as 3 hours ago.
tabs-last-active = آخر نشاط { $ago }
# { $cost }: in US dollars, such as 1.25.
tabs-cost = التكلفة { "\u200F" }{ "\u2066" }${ $cost }{ "\u2069" }

## The session's repositories and branches, in the header

tabs-repos = عدة مستودعات…
tabs-repos-tip = اختر مستودعًا لفتحه على GitHub
# Over the list of them.
tabs-repos-count = المستودعات ({ $count })
tabs-repo-on-github = فتح على GitHub
tabs-repo-without-github = ليس على GitHub
tabs-repo-without-github-tip = ليس له remote على GitHub (origin)
tabs-branches = الفروع…
tabs-branches-tip = فتح مخطط الفروع والتبديل بين المستودعات
tabs-branch-tip = فتح مخطط الفروع
tabs-branch-on-github = فتح على GitHub

## The header as an island over the conversation

# The button that has the plugins' buttons where there is no room for them.
tabs-island-more = لوحات المكوّنات الإضافية
tabs-island-close = طي الترويسة
