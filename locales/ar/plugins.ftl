# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = المكوّنات الإضافية
plugins-search = البحث بالاسم أو بالميزة
plugins-tab-installed = المثبّتة
plugins-tab-find = تصفّح
plugins-tab-updates = التحديثات
plugins-none-match = لا توجد مكوّنات إضافية مطابقة.
plugins-none-to-update = لا توجد مكوّنات إضافية لتحديثها.
plugins-none-installed = لا توجد مكوّنات إضافية مثبّتة بعد.
# GashoPlugins is the repository whose plugins the catalog lists.
plugins-no-catalog = لا يوجد فهرس لـ GashoPlugins.
plugins-catalog-loading = جارٍ تحميل الفهرس…
plugins-catalog-empty = لا توجد مكوّنات إضافية في GashoPlugins.
plugins-catalog-not-loaded = لم يُحمَّل الفهرس بعد.
# Under the title, with no catalog.
plugins-on-server = المكوّنات الإضافية المثبّتة على خادم Gasho.
# { $why }: what the Gasho server says.
plugins-catalog-failed = تعذّر تحميل الفهرس: { $why }

## Updating them all

plugins-update-all = تحديث الكل ({ $count })
# { $name }: the plugin being updated, the { $index }th of { $total }.
plugins-updating-all = جارٍ التحديث ({ $index } من { $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] هل تريد تحديث مكوّن إضافي واحد؟
    [two] هل تريد تحديث مكوّنين إضافيين؟
    [few] هل تريد تحديث { $count } مكوّنات إضافية؟
    [many] هل تريد تحديث { $count } مكوّنًا إضافيًا؟
   *[other] هل تريد تحديث { $count } مكوّن إضافي؟
}
plugins-update-all-how = تُنزَّل الإصدارات الجديدة من GashoPlugins وتحل محل القديمة واحدًا تلو الآخر. ويبدأ كل منها العمل فورًا، على الشاشات المفتوحة وفي gasho-daemon.
plugins-update-all-failed-one = يبقى المكوّن الإضافي الذي يتعذّر تحديثه كما هو، ويستمر تحديث الباقي.
plugins-update-all-leaving = إن غادرت هذه الشاشة، يكتمل تحديث المكوّن الإضافي الجاري، ولا يُحدَّث ما بعده.
plugins-confirm-update = تحديث

## A card and its button

# { $count }: how many kinds of things it asks Gasho to do, beside a lock.
plugins-actions = { $count ->
    [one] إجراء واحد
    [two] إجراءان
    [few] { $count } إجراءات
    [many] { $count } إجراءً
   *[other] { $count } إجراء
}
plugins-asks = ما يطلب من Gasho فعله
plugins-runs = الأوامر التي يشغّلها
plugins-install = تثبيت
plugins-installing = جارٍ التثبيت…
# Said for 2 seconds once it is done, as plugins-updated is.
plugins-installed = تم التثبيت
# It is installed: the button opens its detail.
plugins-is-installed = مثبّت
plugins-update = تحديث
plugins-updating = جارٍ التحديث…
plugins-updated = تم التحديث

## What a plugin may do, one to a line

plugins-may-input = إرسال رسائل إلى الجلسات
plugins-may-launch = بدء الجلسات
plugins-may-remove-session = حذف الجلسات
plugins-may-remove-worktree = حذف الـ worktrees
plugins-may-notification = تلقّي إشعارات الجلسات
plugins-may-terminal = فتح الطرفيات
plugins-may-process = تشغيل الأوامر
plugins-may-github-read = القراءة من GitHub
plugins-may-github-write = الكتابة في GitHub
plugins-may-files-read = قراءة ملفات المستودعات
plugins-may-session-read = قراءة محادثات الجلسات
plugins-may-session-ask = طرح أسئلة على نسخة من الجلسة
# { $name }: plugins-may-process. { $commands }: the commands it may run, with common-dot between them.
plugins-may-process-only = { "\u200F" }{ $name } ({ $commands })
# { $permissions }: the texts above, with common-comma between them.
plugins-permissions = الأذونات: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = لا يعمل على أحد خوادم العمل.
plugins-old-daemon = إصدار gasho-daemon قديم على أحد خوادم العمل.
# Before one, or all of them, are updated. { $servers }: working servers. { $plugins }: the plugins’ names.
plugins-old-daemons = إصدار gasho-daemon قديم على { $servers }، ولذلك لن يعمل هذا الإصدار هناك. حدّث gasho-daemon أولًا.
plugins-old-daemons-of-all = إصدار gasho-daemon قديم على { $servers }، ولذلك لن تعمل هناك الإصدارات الجديدة من هذه المكوّنات الإضافية: { $plugins }. حدّث gasho-daemon أولًا.
plugins-not-in-catalog = ليس في فهرس GashoPlugins.
plugins-absorbed = أصبح هذا جزءًا من Gasho. أزل المكوّن الإضافي.
plugins-two-themes = هناك سمتان مفعّلتان أو أكثر، والمستخدمة منها هي { $theme }. عطّل السمات التي لا تستخدمها.
# { $version }: the newer version. { $api }: the plugin API it is written for, such as 1.31.
plugins-version-needs-api = يتطلب الإصدار { $version } واجهة API { $api }.
plugins-needs-api = لا يمكن لـ Gasho هذا استخدامه (يتطلب واجهة API للمكوّنات الإضافية { $api }).
plugins-disabled = معطّل.
plugins-in-development = قيد التطوير (مرتبط بمجلد)
plugins-web-part = ما يضيفه إلى الشاشات لا يعمل في تطبيق Gasho لسطح المكتب (استخدم Gasho في المتصفح لذلك).
plugins-component-views = ما يضيفه إلى الشاشات لا يعمل في Gasho هذا (يعمل في Gasho Canary).

## Its detail

plugins-asks-nothing = لا ينفّذ إجراءات على الجلسات أو الـ worktrees
plugins-where = مكان العمل
plugins-where-everywhere = في التطبيق وعلى كل خوادم العمل
plugins-where-app = في التطبيق فقط
plugins-where-hub = في التطبيق وعلى خادم Gasho
plugins-where-hub-and-everywhere = في التطبيق وعلى خادم Gasho وعلى كل خوادم العمل
plugins-where-unknown = قد يعمل أيضًا خارج التطبيق
plugins-open-settings = فتح إعدادات هذا المكوّن الإضافي
plugins-enabled-at-once = يُفعَّل فور تثبيته.
plugins-detail-installing = جارٍ التثبيت…
plugins-detail-updating = جارٍ التحديث…
plugins-detail-changing = جارٍ التغيير…
plugins-update-to = التحديث إلى الإصدار { $version }
plugins-enable = تفعيل
plugins-disable = تعطيل
plugins-remove = إزالة
# Of one linked from a folder being developed: the folder stays.
plugins-remove-link = إزالة (حذف الرابط)
plugins-disabled-everywhere = معطّل، ولذلك لا يعمل على أي خادم عمل.
plugins-no-working-servers = لا توجد خوادم عمل مسجّلة بعد.

## How its part on a working server stands

plugins-state-running = يعمل
plugins-state-stopped = جارٍ البدء
plugins-state-off = متوقف
plugins-state-old = إصدار gasho-daemon قديم
plugins-state-failed = فشل

## Before it is installed

plugins-install-ask = هل تريد تثبيت { $name }؟
# { $version }: such as v1.2.0.
plugins-version-description = { "\u200F" }{ $version } · { $description }
plugins-install-note = يُفعَّل فور تثبيته. تعمل المكوّنات الإضافية بأذونات شاشات Gasho نفسها.
plugins-install-servers = الجزء الذي يعمل على خوادم العمل يعمل عليها جميعًا، بما فيها ما تسجّله لاحقًا.

## Removing it, with 元に戻す

plugins-removed = تمت إزالة { $name }
# 元に戻す was pressed: it was kept.
plugins-restored = تمت استعادة { $name }

## Its settings

plugins-setting-shared = مشترك بين كل الأجهزة
plugins-not-a-number = أدخل رقمًا.

## Errors

plugins-not-installed-now = تعذّر التثبيت.
plugins-not-updated = تعذّر التحديث.
plugins-not-updated-to = تعذّر التحديث إلى { $version }.
plugins-not-removed = تعذّرت الإزالة.
# { $failed }: one of the texts above, or common-not-changed. { $why }: why, as a sentence.
plugins-failed-why = { "\u200F" }{ $failed } { $why }
# Why a screen that needs a plugin, such as Just Chat or the terminal, cannot be used.
plugins-is-missing = المكوّن الإضافي غير مثبّت.
plugins-is-disabled = المكوّن الإضافي معطّل.
plugins-api-unsupported = هذا الإصدار من واجهة API للمكوّنات الإضافية غير مدعوم.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

# app: what the plugin's manifest calls that part.
plugins-part-none = ليس لهذا المكوّن الإضافي component يعمل في التطبيق (app).
# { $api }, { $wanted }: such as 2.1.
plugins-part-newer-api = يمكن لـ Gasho هذا تشغيل أجزاء app حتى الإصدار { $api } من واجهة API للمكوّنات الإضافية (يتطلب هذا المكوّن الإضافي { $wanted }).
plugins-part-disabled = { $name } معطّل.
plugins-part-unavailable = لا يمكن تشغيل أجزاء app على هذا الجهاز.
plugins-part-not-here = لا يمكن تشغيل أجزاء app من المكوّنات الإضافية في هذه الشاشة.
plugins-part-no-wasmtime = تعذّر تجهيز wasmtime: { $error }
plugins-part-no-thread = لا يمكن بدء مؤشر ترابط المكوّن الإضافي: { $error }
plugins-part-no-runtime = لا يمكن تجهيز بيئة تشغيل المكوّن الإضافي: { $error }
plugins-part-stopped = توقف المكوّن الإضافي.
# The app itself failed at running it.
plugins-part-panicked = أُوقف المكوّن الإضافي بسبب مشكلة في Gasho أثناء تشغيله.
plugins-part-failed = حدث خطأ. للتفاصيل، راجع سجل Gasho.
plugins-component-wrong-shape = بنية الـ component غير صحيحة: { $error }
plugins-component-too-large = الـ component كبير جدًا ({ $size } بايت).
plugins-component-unread = تعذّرت قراءة الـ component: { $error }
# What the part asked the Gasho server.
plugins-call-no-answer = لم يستجب خادم Gasho.
plugins-call-not-sent = تعذّر الإرسال إلى خادم Gasho.
plugins-call-bad-json = القيمة ليست JSON.
# In the operations log. { $name }: the plugin. { $method }: what its part called, by its name in the code.
plugins-log-call = { "\u200F" }{ $name }: { $method }
# The view is not one the part has open.
plugins-view-missing = لم يعد هذا العرض موجودًا. أعد فتحه.
# In place of the part of a view that a newer Gasho draws, such as a button.
plugins-view-unknown-part = لا يمكن لهذا الإصدار من Gasho عرض هذا الجزء
plugins-view-bad-tree = بنية شجرة العرض غير صحيحة.
plugins-view-no-part = جزء المكوّن الإضافي الذي يعرض هذه الشاشة لا يعمل الآن.
plugins-view-starting = جارٍ البدء…
plugins-view-old-daemon = إصدار gasho-daemon على خادم العمل هذا قديم ولا يمكنه تشغيل هذا المكوّن الإضافي. حدّث gasho-daemon.
plugins-view-part-failed = تعذّر تشغيل المكوّن الإضافي.
plugins-view-server-missing = تعذّر العثور على خادم العمل الخاص بهذه الشاشة.
plugins-view-server-offline = لا يوجد اتصال بـ { $server }، ولذلك لا يمكن عرض هذه الشاشة.
# { $why }: one of the two after it, plugins-state-off and the others like it, or what failed.
plugins-view-unusable = لا يمكن عرض هذه الشاشة لأن { $plugin } غير متاح على { $server } ({ $why }).
plugins-view-why-old = الإصدار الذي يعمل هناك لا يمكنه عرضها
plugins-view-why-not-there = غير مثبّت هناك
plugins-view-too-many = عدد شاشات المكوّنات الإضافية المفتوحة كبير جدًا. أغلق الشاشات الأخرى.
plugins-view-timed-out = استغرق الأمر وقتًا أطول من اللازم، ولذلك أُوقف.
# What was done in a view, and is not told to its part. { $why }: one of the texts here, as a sentence.
plugins-view-offline = خادم العمل غير متصل. يمكنك المتابعة من حيث توقفت عند عودة الاتصال.
plugins-view-still-loading = يجري تحميل الشاشة. انتظر قليلًا ثم حاول مرة أخرى.
plugins-view-not-sent-why = تعذّر الإرسال. { $why }
plugins-view-hub-lost-unsent = تعذّر الإرسال بسبب انقطاع الاتصال بخادم Gasho.
plugins-view-server-lost = انقطع الاتصال بخادم العمل، ولذلك لا تُعرف النتيجة.
plugins-view-server-lost-unsent = تعذّر الإرسال بسبب انقطاع الاتصال بخادم العمل.
plugins-view-part-lost = توقف المكوّن الإضافي، ولذلك لا تُعرف النتيجة.
plugins-view-part-lost-unsent = تعذّر الإرسال بسبب توقف المكوّن الإضافي.
plugins-view-no-terminal = طرفية هذه الجلسة غير مفتوحة.
# Under a field of numbers.
plugins-number-between = أدخل رقمًا من { $min } إلى { $max }.
plugins-number-at-least = أدخل رقمًا لا يقل عن { $min }.
plugins-number-at-most = أدخل رقمًا لا يزيد على { $max }.
# The parts of a view.
plugins-view-board-keys = انقله بمفاتيح الأسهم، ثم ضعه بمفتاح Enter. ويعيده Esc إلى مكانه.
plugins-view-menu = القائمة
plugins-view-details = التفاصيل
plugins-view-pick = اختيار
plugins-view-choose = اختر خيارًا
plugins-view-option = { "\u200F" }{ $option } ({ $hint })
plugins-view-remove = إزالة { $name }
plugins-view-lines-before = { $count ->
    [one] عرض سطر سابق واحد
    [two] عرض سطرين سابقين
    [few] عرض { $count } أسطر سابقة
    [many] عرض { $count } سطرًا سابقًا
   *[other] عرض { $count } سطر سابق
}
plugins-view-lines-after = { $count ->
    [one] عرض سطر آخر
    [two] عرض سطرين آخرين
    [few] عرض { $count } أسطر أخرى
    [many] عرض { $count } سطرًا آخر
   *[other] عرض { $count } سطر آخر
}
plugins-view-bad-image = لا يمكن قراءة تنسيقها
# The list to pick from, under a button of a view.
plugins-view-filter = تصفية
plugins-view-create = إنشاء «{ $name }»
plugins-view-picker-loading = جارٍ التحميل…
plugins-view-picker-none = لا توجد نتائج مطابقة.
plugins-view-picker-more = هناك نتائج أخرى. أكمل كتابة الاسم.
plugins-view-picker-apply = تطبيق
# The sessions, worktrees and conversations in a view.
plugins-view-unknown-server = خادم عمل غير معروف: { $server }.
plugins-view-no-session = لم يُعثر على هذه الجلسة ({ $id }). إما أنها انتهت، أو أن gasho-daemon على خادم العمل الخاص بها غير متصل.
plugins-view-no-worktree = لم يُعثر على هذا الـ worktree ({ $path }).
plugins-view-one-talk = يمكن للشاشة عرض محادثة واحدة فقط.
plugins-view-not-managed = لا تُعرض هذه الجلسة لأنها لم تبدأ من Gasho.
plugins-view-may-not-send = ليس لدى { $plugin } إذن بإرسال رسائل إلى الجلسات (permissions في gasho-plugin.json).
plugins-view-talk-unread = تعذّرت قراءة المحادثة: { $why }
plugins-view-talk-waits = بانتظارك. أجب في شاشة الجلسة.
plugins-view-talk-works = قيد العمل…
# In place of what was to be opened: the plugin has none such.
plugins-no-page = هذه الصفحة غير موجودة.
plugins-no-panel = هذه اللوحة غير موجودة.
plugins-no-settings = لا توجد شاشة إعدادات.
plugins-no-tile = هذه البطاقة غير موجودة.
plugins-no-view = هذه الشاشة غير موجودة.
plugins-not-on-server = هذا المكوّن الإضافي غير مثبّت على خادم Gasho.
# At the top or the bottom of the screen. { $why }: what the plugin or the Gasho server says.
plugins-says = { "\u200F" }{ $plugin }: { $why }
plugins-list-not-moved = تعذّر نقل «{ $session }» ({ $why }).
