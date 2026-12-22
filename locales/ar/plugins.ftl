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
# { $permissions }: the texts above, with common-comma between them.
plugins-permissions = الأذونات: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = لا يعمل على أحد خوادم العمل.
plugins-old-daemon = إصدار gasho-daemon قديم على أحد خوادم العمل.
plugins-not-in-catalog = ليس في فهرس GashoPlugins.
plugins-absorbed = أصبح هذا جزءًا من Gasho. أزل المكوّن الإضافي.
plugins-two-themes = هناك سمتان مفعّلتان أو أكثر، والمستخدمة منها هي { $theme }. عطّل السمات التي لا تستخدمها.
# { $version }: the newer version. { $api }: the plugin API it is written for, such as 1.31.
plugins-version-needs-api = يتطلب الإصدار { $version } واجهة API { $api }.
plugins-needs-api = لا يمكن لـ Gasho هذا استخدامه (يتطلب واجهة API للمكوّنات الإضافية { $api }).
plugins-disabled = معطّل.
plugins-in-development = قيد التطوير (مرتبط بمجلد)
plugins-web-part = ما يضيفه إلى الشاشات لا يعمل في تطبيق Gasho لسطح المكتب (استخدم Gasho في المتصفح لذلك).

## Its detail

plugins-asks-nothing = لا ينفّذ إجراءات على الجلسات أو الـ worktrees
plugins-where = مكان العمل
plugins-where-everywhere = في التطبيق وعلى كل خوادم العمل
plugins-where-app = في التطبيق فقط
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
plugins-version-description = { $version } · { $description }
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
plugins-failed-why = { $failed } { $why }
plugins-waiting = هناك تغيير آخر ما زال جاريًا.
# Why a screen that needs a plugin, such as Just Chat or the terminal, cannot be used.
plugins-is-missing = المكوّن الإضافي غير مثبّت.
plugins-is-disabled = المكوّن الإضافي معطّل.
plugins-api-unsupported = هذا الإصدار من واجهة API للمكوّنات الإضافية غير مدعوم.
# What was asked of a plugin may have been done or not.
plugins-result-unknown = انقطع الاتصال بخادم Gasho، ولذلك فالنتيجة غير معروفة.
