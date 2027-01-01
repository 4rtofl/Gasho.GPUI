# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = الرئيسية
sidebar-devices = الأجهزة
# Beside 端末: a gasho-daemon or the Gasho server can be updated.
sidebar-devices-update = تحديث
sidebar-plugins = المكوّنات الإضافية
sidebar-automations = الأتمتة
sidebar-more = أدوات أخرى
# { $name }: the plugin a row above it is of.
sidebar-more-plugin = المكوّن الإضافي { $name }
sidebar-more-settings = تخصيص الشريط الجانبي
sidebar-settings = الإعدادات
sidebar-accounts = الحسابات
# Beside アカウント: an account has to be logged in to again.
sidebar-accounts-login = تسجيل الدخول
# What the mark on an item tells while the items show as icons alone, after the item's name.
sidebar-mark-updates = { $count ->
    [one] يتوفر تحديث واحد
    [two] يتوفر تحديثان
    [few] تتوفر { $count } تحديثات
    [many] يتوفر { $count } تحديثًا
   *[other] يتوفر { $count } تحديث
}
sidebar-mark-notices = { $count ->
    [one] إشعار واحد
    [two] إشعاران
    [few] { $count } إشعارات
    [many] { $count } إشعارًا
   *[other] { $count } إشعار
}
sidebar-mark-update = يتوفر تحديث
# At the top of a narrow window, while the Gasho server is not connected.
sidebar-reconnecting = جارٍ إعادة الاتصال…

## The Reactions

sidebar-reactions-none = لا توجد Reactions بعد
sidebar-reactions-unfold = توسيع
sidebar-reactions-fold = طي
# The title of those left out of the row, the one that ran last first.
sidebar-reactions-by-run = الأحدث تشغيلًا أولًا
# In place of when a Reaction ran last.
sidebar-reactions-not-run = لم يعمل بعد

## The list of worktrees

sidebar-worktrees = Worktrees
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-worktrees-of = Worktrees · { $repos }
# The buttons at the title's right, under the pointer.
sidebar-clone = استنساخ مستودع
sidebar-order-reset = استعادة الترتيب حسب آخر استخدام
# The list of the sessions a plugin makes in the sidebar, where it cannot be shown. { $why }: why, such as the first of them.
sidebar-list-not-started = لم يبدأ بعد
sidebar-list-not-shown = تُعرض الـ worktrees لأنه لا يمكن عرض قائمة { $plugin } (السبب في شاشة المكوّن الإضافي).
sidebar-list-trouble = قائمة الجلسات في الشريط الجانبي: { $why }
# At a worktree's right, in little room: it is being deleted, or a session in it waits for the person.
sidebar-worktree-deleting = جارٍ الحذف
sidebar-worktree-waiting = بانتظارك
# The mark that shows the worktrees nested under one, or hides them.
sidebar-worktree-unfold = توسيع
sidebar-worktree-fold = طي
# What a worktree with a name of its own is: its branch, or its folder.
sidebar-worktree-branch = الفرع { $branch }
sidebar-worktree-folder = المجلد { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = التصفية حسب المستودع
sidebar-filter-grouping = التجميع حسب
sidebar-filter-flat = بلا تجميع
sidebar-filter-by-repo = المستودع
sidebar-filter-by-status = قيد العمل أو خاملة
# Under headings the person makes, each worktree put there by hand.
sidebar-filter-by-hand = حالاتك الخاصة
sidebar-filter-view = العرض
sidebar-filter-nest = عرض الـ worktrees متداخلة
sidebar-filter-manage = إضافة مستودعات أو إزالتها…
# The button that opens it, under the pointer; { $states } is the two after it, with common-comma between.
sidebar-filter-button = التصفية والتجميع
sidebar-filter-button-on = التصفية والتجميع ({ $states })
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-filter-on-repos = التصفية: { $repos }
# { $grouping }: such as sidebar-filter-by-repo.
sidebar-filter-on-grouping = التجميع حسب: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = بانتظارك
sidebar-group-waiting-tip = الـ worktrees التي فيها جلسة بانتظار ردك على طلب إذن أو سؤال، أو موافقتك على خطة
sidebar-group-busy = قيد العمل
sidebar-group-busy-tip = الـ worktrees التي فيها جلسة يعمل فيها Claude
sidebar-group-idle = خاملة
sidebar-group-idle-tip = الـ worktrees التي ينتظر فيها Claude توجيهك التالي
sidebar-group-offline-tip = الـ worktrees التي فيها جلسات على خادم عمل غير متصل
sidebar-group-none = بلا جلسات
sidebar-group-none-tip = الـ worktrees التي ليست فيها جلسات (التي انتهت جلساتها، والتابعة لمستودعات مضافة، ومنها ما هو على خادم عمل غير متصل)
sidebar-group-other = أخرى
sidebar-group-outside = خارج المستودعات
sidebar-group-outside-tip = { $machine } · مجلدات خارج المستودعات
# Beside a repository's name, where another has the same and the folder of this one is not known.
sidebar-group-folder-unknown = مجلد غير معروف
# At a folded heading's right: how many of its worktrees wait for the person.
sidebar-group-waiting-count = { $count } بانتظارك

## Starting a session from a heading

# { $group }: the heading, such as a repository's name.
sidebar-launch-in = بدء جلسة جديدة في { $group }
sidebar-launch-with-agent = البدء مع اختيار الوكيل
sidebar-launch-with-account = البدء مع اختيار الوكيل والحساب
sidebar-launch-failed = تعذّر بدء الجلسة.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = جارٍ الاستئناف
sidebar-state-waiting = بانتظارك
sidebar-state-failed = خطأ
sidebar-failed-tip-reason = { "\u200F" }{ $name }: { $reason }
sidebar-failed-tip-more = المزيد: { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = أدخل اسمًا.
sidebar-name-too-long = الحد الأقصى لطول الاسم { $count } حرفًا.
sidebar-name-control = لا يمكن استخدام فواصل الأسطر أو أحرف التحكم في الاسم.
sidebar-delete-outside = لا يمكن من Gasho حذف المجلدات الموجودة خارج مستودع Git.
sidebar-delete-main = لا يمكن حذف الـ worktree الرئيسي للمستودع (أي مجلد المستودع نفسه).
sidebar-delete-outdated = إصدار gasho-daemon على { $machine } قديم ولا يتيح حذف الـ worktrees. حدّث gasho-daemon.
sidebar-remove-outdated = إصدار gasho-daemon على { $machine } قديم ولا يتيح إزالة المستودعات. حدّث gasho-daemon.
sidebar-remove-not-added = لم يُضَف هذا المستودع على { $machine }.
