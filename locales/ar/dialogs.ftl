# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

# { $name }: a working server.
dialogs-daemon-too-old = حدّث gasho-daemon على { $name } إلى الإصدار 0.9.0 أو أحدث لاستخدام هذه الميزة.
# Beside a working server's name, as common-folder is beside a folder.
dialogs-working-server = خادم العمل
# Beside a worktree's name, or in dialogs-repo-unregister-staying.
dialogs-sessions = { $count ->
    [one] جلسة واحدة
    [two] جلستان
    [few] { $count } جلسات
    [many] { $count } جلسة
   *[other] { $count } جلسة
}
# The button of a dialog that renames, and the same while it does.
dialogs-rename-run = إعادة التسمية
dialogs-renaming = جارٍ إعادة التسمية…
# Before a colon and why, as dialogs-not-deleted and dialogs-end-outside-failed.
dialogs-not-renamed = تعذّرت إعادة التسمية
dialogs-not-deleted = تعذّر الحذف
# At the top of the window: the session or the worktree { $name } was not deleted, for { $error }, a sentence.
dialogs-not-removed = { "\u200F" }«{ $name }»: { $error }
dialogs-session-gone = لم يُعثر على الجلسة

## Registering repositories

dialogs-repos-title = إضافة مستودعات أو إزالتها
dialogs-repos-note = تظهر الـ worktrees الخاصة بكل مستودع تضيفه في الشريط الجانبي، حتى دون محادثة في Gasho. ولكل خادم عمل مستودعاته الخاصة.
dialogs-repos-no-server = لا توجد خوادم عمل.
dialogs-repos-old = إصدار gasho-daemon على خادم العمل هذا قديم ولا يتيح إضافة المستودعات. حدّث gasho-daemon.
dialogs-repos-offline = تظهر هنا المستودعات التي أضفتها بعد اتصال الخادم.
dialogs-repos-none = لا توجد مستودعات مضافة.
# Beside a repository.
dialogs-repos-worktrees = { $count ->
    [one] { "\u200F" }worktree واحد
    [two] { $count } worktrees
    [few] { $count } worktrees
    [many] { $count } worktree
   *[other] { $count } worktree
}
# Takes a repository off the list; its folder stays.
dialogs-repos-unregister = إزالة
dialogs-repos-unregistering = جارٍ الإزالة…
dialogs-repos-not-unregistered = تعذّرت الإزالة.
dialogs-repos-offered = مستودعات يمكن إضافتها
dialogs-repos-search = التصفية حسب اسم المستودع أو مساره
dialogs-repos-no-match = لا توجد مستودعات مطابقة.
dialogs-repos-offers-old = إصدار gasho-daemon على خادم العمل هذا قديم ولا يتيح اقتراح المستودعات. حدّث gasho-daemon لعرض الاقتراحات.
dialogs-repos-none-trusted = لا توجد مستودعات Git في المجلدات التي يثق بها Claude Code.
dialogs-repos-all-registered = أُضيفت كل المستودعات الموجودة في المجلدات التي يثق بها Claude Code.
# Over the field of the folder's path.
dialogs-repos-other-folder = إضافة مجلد غير مدرج (إذا كان مجلد worktree، أو مجلدًا يضم عدة worktrees، فسيُضاف المستودع التابع له)
dialogs-repos-register = إضافة
dialogs-repos-not-absolute = أدخل المسار المطلق للمجلد.
dialogs-repos-registered = تمت إضافة { $path }
dialogs-repos-not-registered = تعذّرت الإضافة.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = هل تريد إزالة هذا المستودع؟
dialogs-repo-unregister-does = يُزال { $name } من المستودعات المضافة على { $server }، ولا تُحذف مجلداته ولا ملفاته.
# { $sessions } is dialogs-sessions.
dialogs-repo-unregister-staying = { $count ->
    [one] يبقى في القائمة بعد الإزالة worktree واحد به جلسات ({ $sessions }).
    [two] تبقى في القائمة بعد الإزالة { $count } worktrees بها جلسات ({ $sessions }).
    [few] تبقى في القائمة بعد الإزالة { $count } worktrees بها جلسات ({ $sessions }).
    [many] يبقى في القائمة بعد الإزالة { $count } worktree به جلسات ({ $sessions }).
   *[other] يبقى في القائمة بعد الإزالة { $count } worktree به جلسات ({ $sessions }).
}
dialogs-repo-unregister-leaving = { $count ->
    [one] يختفي من القائمة worktree واحد بلا جلسات.
    [two] تختفي من القائمة { $count } worktrees بلا جلسات.
    [few] تختفي من القائمة { $count } worktrees بلا جلسات.
    [many] يختفي من القائمة { $count } worktree بلا جلسات.
   *[other] يختفي من القائمة { $count } worktree بلا جلسات.
}
dialogs-repo-unregister-run = إزالة
dialogs-repo-unregister-running = جارٍ الإزالة…
dialogs-repo-unregister-failed = تعذّرت إزالة المستودع.

## Naming a worktree, and several at once

dialogs-worktree-name-note = يعرض الشريط الجانبي هذا الاسم بدلًا من اسم الفرع، على كل الأجهزة. امسح الاسم للعودة إلى اسم الفرع.
dialogs-worktree-name-clear = مسح الاسم
dialogs-worktree-names-title = { $count ->
    [one] إعادة تسمية worktree واحد
    [two] إعادة تسمية { $count } worktrees
    [few] إعادة تسمية { $count } worktrees
    [many] إعادة تسمية { $count } worktree
   *[other] إعادة تسمية { $count } worktree
}
dialogs-worktree-names-note = يحل النص البديل محل نص البحث أينما ورد في الأسماء الحالية (أو في اسم الفرع إن لم يكن هناك اسم).
dialogs-worktree-names-search = نص البحث
dialogs-worktree-names-replace = النص البديل
# What a worktree is called after: its name becomes empty, and its branch shows.
dialogs-worktree-names-cleared = { $branch } (مسح الاسم)
dialogs-worktree-names-unchanged = دون تغيير
dialogs-worktree-names-run = إعادة تسمية ({ $count })

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = هل تريد حذف هذا الـ worktree؟
# What deleting it does, or deleting several, by what is in them: no session, { $count }, or { $count } of Claude Code
# alone.
dialogs-worktree-remove-does = تُحذف الملفات من القرص (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] تُنهى الجلسة الموجودة بالداخل، وتُحذف الملفات من القرص (git worktree remove).
    [two] تُنهى الجلستان الموجودتان بالداخل، وتُحذف الملفات من القرص (git worktree remove).
    [few] تُنهى { $count } جلسات موجودة بالداخل، وتُحذف الملفات من القرص (git worktree remove).
    [many] تُنهى { $count } جلسة موجودة بالداخل، وتُحذف الملفات من القرص (git worktree remove).
   *[other] تُنهى { $count } جلسة موجودة بالداخل، وتُحذف الملفات من القرص (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] يُنهى Claude Code في الجلسة الموجودة بالداخل، وتُحذف الملفات من القرص (git worktree remove).
    [two] يُنهى Claude Code في الجلستين الموجودتين بالداخل، وتُحذف الملفات من القرص (git worktree remove).
    [few] يُنهى Claude Code في { $count } جلسات موجودة بالداخل، وتُحذف الملفات من القرص (git worktree remove).
    [many] يُنهى Claude Code في { $count } جلسة موجودة بالداخل، وتُحذف الملفات من القرص (git worktree remove).
   *[other] يُنهى Claude Code في { $count } جلسة موجودة بالداخل، وتُحذف الملفات من القرص (git worktree remove).
}
# Right after one of the three above.
dialogs-worktree-remove-stops = { " " }تتوقف الجلسات التي ما زالت قيد العمل قبل إتمام عملها.
dialogs-worktree-remove-kept = تبقى المحادثات على { $server }.
dialogs-worktree-remove-branch = حذف الفرع المحلي { $branch } أيضًا
dialogs-worktree-remove-forced = تجاهل التغييرات والحذف
# In place of the branch's name.
dialogs-worktree-no-branch = (لا يوجد)
# One of these two, or both listed, are the { $changes } of dialogs-worktree-kept and dialogs-bulk-remove-has.
dialogs-changes-uncommitted = { $count ->
    [one] تغيير واحد غير مودَع
    [two] تغييران غير مودَعين
    [few] { $count } تغييرات غير مودَعة
    [many] { $count } تغييرًا غير مودَع
   *[other] { $count } تغيير غير مودَع
}
dialogs-changes-unpushed = { $count ->
    [one] إيداع واحد لم يُدفع
    [two] إيداعان لم يُدفعا
    [few] { $count } إيداعات لم تُدفع
    [many] { $count } إيداعًا لم يُدفع
   *[other] { $count } إيداع لم يُدفع
}
dialogs-worktree-kept = لم يُحذف لأن فيه { $changes }. وسيُفقد ذلك عند الحذف.
# Why it cannot be deleted now, as dialogs-worktree-server-gone.
dialogs-worktree-removing = جارٍ حذفه.
dialogs-worktree-server-gone = لم يعد خادم العمل الخاص به في القائمة.
dialogs-bulk-remove-title = { $count ->
    [one] هل تريد حذف worktree واحد؟
    [two] هل تريد حذف { $count } worktrees؟
    [few] هل تريد حذف { $count } worktrees؟
    [many] هل تريد حذف { $count } worktree؟
   *[other] هل تريد حذف { $count } worktree؟
}
dialogs-bulk-remove-kept = تبقى المحادثات على خوادم العمل الخاصة بها.
dialogs-bulk-remove-left-out = { "\u200F" }worktrees لن تُحذف
dialogs-bulk-remove-branches = حذف فروعها المحلية أيضًا
# Under a worktree that was not deleted.
dialogs-bulk-remove-has = فيه { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] لم يُحذف worktree واحد لأن فيه تغييرات غير مودَعة أو إيداعات لم تُدفع. وستُفقد هذه التغييرات عند الحذف.
    [two] لم تُحذف { $count } worktrees لأن فيها تغييرات غير مودَعة أو إيداعات لم تُدفع. وستُفقد هذه التغييرات عند الحذف.
    [few] لم تُحذف { $count } worktrees لأن فيها تغييرات غير مودَعة أو إيداعات لم تُدفع. وستُفقد هذه التغييرات عند الحذف.
    [many] لم يُحذف { $count } worktree لأن فيها تغييرات غير مودَعة أو إيداعات لم تُدفع. وستُفقد هذه التغييرات عند الحذف.
   *[other] لم يُحذف { $count } worktree لأن فيها تغييرات غير مودَعة أو إيداعات لم تُدفع. وستُفقد هذه التغييرات عند الحذف.
}
# Beside a worktree's name.
dialogs-bulk-remove-done = تم الحذف
dialogs-bulk-remove-run = { $count ->
    [one] حذف worktree واحد
    [two] حذف { $count } worktrees
    [few] حذف { $count } worktrees
    [many] حذف { $count } worktree
   *[other] حذف { $count } worktree
}
dialogs-bulk-remove-running = جارٍ الحذف… ({ $done } من { $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = هل تريد نقل محادثات هذا الـ worktree إلى Gasho؟
dialogs-end-outside-note = يُنهى Claude Code في هذه المحادثات المفتوحة خارج Gasho (في Orca أو الطرفية).
dialogs-end-outside-working = يُنهى Claude Code في هذه المحادثات المفتوحة خارج Gasho (في Orca أو الطرفية). وتتوقف المحادثات التي ما زالت قيد العمل قبل إتمام عملها.
dialogs-end-outside-kept = تبقى المحادثات على { $server }. لمتابعة أي منها في Gasho، أعد فتحها من المحادثات السابقة على يمين علامات التبويب.
dialogs-end-outside-run = إنهاء Claude Code
dialogs-end-outside-running = جارٍ الإنهاء…
dialogs-end-outside-failed = تعذّر إنهاء Claude Code
dialogs-end-outside-changed = تغيّرت المحادثات أو حالة عملها. راجع القائمة، ثم اضغط «إنهاء Claude Code» مرة أخرى.
dialogs-end-outside-none-left = لم تبقَ جلسات خارج Gasho يمكن إنهاؤها.
dialogs-end-outside-no-server = لم يُعثر على خادم العمل.
dialogs-end-outside-offline = خادم العمل غير متصل.
dialogs-end-outside-old = لا يدعم خادم العمل هذا إنهاء الجلسات خارج Gasho.

## Forking a session

dialogs-fork-title = تفريع
dialogs-fork-note = تبدأ في المجلد نفسه جلسة جديدة تتضمن المحادثة حتى الآن. ويمكنك مواصلة استخدام الجلسة الأصلية.
dialogs-fork-name = اسم الجلسة الجديدة (يظهر أيضًا في التطبيق الرسمي)
dialogs-fork-name-codex = اسم الجلسة الجديدة (يظهر أيضًا في Codex)
# The name a fork of the session { $name } gets unless another is typed, kept with the session.
dialogs-fork-name-of = { $name } (تفريع)
dialogs-fork-name-empty = أدخل اسمًا.
dialogs-fork-name-long = الحد الأقصى لطول الاسم 60 حرفًا.
dialogs-fork-name-control = لا يمكن استخدام فواصل الأسطر أو أحرف التحكم في الاسم.
# { $name }: an account.
dialogs-fork-account-own = { $name } (حساب الجلسة الأصلية)
dialogs-fork-run = تفريع
dialogs-fork-running = جارٍ البدء…
dialogs-fork-failed = تعذّر تفريع الجلسة.
dialogs-fork-opened = فُتحت الجلسة المتفرعة.

## Renaming a session

dialogs-session-rename-claude = يتغير الاسم في Gasho وفي التطبيق الرسمي. ويُبلَّغ Claude Code به عبر { "\u2066/rename\u2069" } (وإن كان قيد العمل، فبعد انتهائه).
dialogs-session-rename-codex = يتغير الاسم في Gasho وفي Codex.
dialogs-session-rename-antigravity = يتغير الاسم في Gasho. أما عنوان المحادثة في Antigravity فيبقى كما هو.
dialogs-session-rename-qwen = يتغير الاسم في Gasho. أما عنوان المحادثة في Qwen Code فيبقى كما هو.
dialogs-session-renamed = تم تغيير الاسم.
dialogs-session-not-renamed = تعذّر تغيير الاسم.

## Deleting a session

dialogs-session-remove-title = هل تريد حذف هذه الجلسة؟
dialogs-session-remove-does = تُزال «{ $name }» من قائمة Gasho.
dialogs-session-remove-does-claude = يُنهى Claude Code في «{ $name }»، وتُزال الجلسة من قائمة Gasho.
# This and the next come right after one of the two above.
dialogs-session-remove-stops = { " " }وتتوقف قبل إتمام عملها.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }ولن تُرسل الرسالة التي تنتظر الإرسال.
    [two] { " " }ولن تُرسل الرسالتان اللتان تنتظران الإرسال.
    [few] { " " }ولن تُرسل { $count } رسائل تنتظر الإرسال.
    [many] { " " }ولن تُرسل { $count } رسالة تنتظر الإرسال.
   *[other] { " " }ولن تُرسل { $count } رسالة تنتظر الإرسال.
}
dialogs-session-remove-kept = تبقى المحادثة على { $server }. يمكنك إعادة فتحها من المحادثات السابقة على يمين علامات التبويب.
dialogs-session-remove-kept-terminal = تبقى المحادثة على { $server }. يمكنك إعادة فتحها باستخدام { $command } في الطرفية.
dialogs-session-remove-kept-codex = تبقى المحادثة في Codex. يمكنك فتحها باستخدام codex resume على { $server }.
dialogs-session-remove-kept-agent = تبقى المحادثة في { $agent } على { $server }. يمكنك إعادة فتحها من المحادثات السابقة على يمين علامات التبويب (دون الصور التي أرسلتها).

## The menus a right click opens

dialogs-menu-rename = إعادة التسمية…
dialogs-menu-delete = حذف…
# Takes a repository off the list; its folder stays. The next names it, in the menu of its worktree.
dialogs-menu-unregister = إزالة…
dialogs-menu-unregister-named = إزالة { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { "\u200F" }worktree واحد محدد
    [two] { "\u200F" }{ $count } worktrees محددة
    [few] { "\u200F" }{ $count } worktrees محددة
    [many] { "\u200F" }{ $count } worktree محدد
   *[other] { "\u200F" }{ $count } worktree محدد
}
dialogs-menu-worktrees-kept = لا يمكن حذف أي من الـ worktrees المحددة.
dialogs-menu-fork = تفريع…
dialogs-menu-pin = تثبيت علامة التبويب
dialogs-menu-unpin = إلغاء تثبيت علامة التبويب
# Over the kinds of accounts to add.
dialogs-menu-account-add = إضافة إلى { $server }
dialogs-menu-account-add-old = حدّث gasho-daemon لاستخدام هذا
# { $provider }: a kind of accounts, such as Codex.
dialogs-menu-account-default = تعيينه افتراضيًا لـ { $provider }
# Checked while the account is in the Cyber Verification Program.
dialogs-menu-account-cvp = { "\u200F" }CVP مفعّل
dialogs-menu-account-cvp-note = إظهار «CVP» بجانب اسم النموذج في جلسات Opus وSonnet وMythos
# Of an API connection.
dialogs-menu-account-remove = إزالة…
dialogs-menu-account-logout = تسجيل الخروج…

## Before a button of a plugin's view does what it does

# The title and the button, for one that has no text of its own.
dialogs-plugin-button-title = تأكيد
dialogs-plugin-button-yes = متابعة
