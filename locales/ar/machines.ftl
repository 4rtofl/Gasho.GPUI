# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = يتوفر تحديث لتطبيق Gasho App
machines-can-update-both =
    { $count ->
        [one] يمكن تحديث Gasho App وآلة واحدة
        [two] يمكن تحديث Gasho App وآلتين
        [few] يمكن تحديث Gasho App و{ $count } آلات
        [many] يمكن تحديث Gasho App و{ $count } آلة
       *[other] يمكن تحديث Gasho App و{ $count } آلة
    }
machines-can-update =
    { $count ->
        [one] يمكن تحديث آلة واحدة
        [two] يمكن تحديث آلتين
        [few] يمكن تحديث { $count } آلات
        [many] يمكن تحديث { $count } آلة
       *[other] يمكن تحديث { $count } آلة
    }
machines-update-all = تحديث الكل
machines-checking = جارٍ البحث عن أحدث الإصدارات
machines-all-latest = كل شيء محدّث
machines-updating = جارٍ التحديث
machines-restarting = جارٍ إعادة التشغيل
machines-coming = جارٍ تثبيت Daemon

## The page of a machine

machines-not-reached = إذا لم تكن هناك مشكلة في الطاقة أو الشبكة، فأعد تشغيل Daemon.
machines-restart = إعادة تشغيل Daemon
machines-software = البرامج
machines-screen = التحكم في الشاشة
machines-connection = الاتصال والإصدارات
machines-edit = تعديل
machines-unregister-title = هل تريد إلغاء تسجيل «{ $name }»؟

## The devices that are no machine

machines-devices = أجهزة أخرى
machines-device-add = إضافة جهاز
machines-devices-none = لا توجد أجهزة مسجّلة.
machines-device-add-title = إضافة جهاز
machines-device-add-note = افتح Gasho على الجهاز الجديد وأدخل عنوان خادم الترحيل وهذا الرمز.
machines-device-address = العنوان
machines-device-code = رمز التسجيل

## Updating (src/ui/trial/update_together.rs)

machines-update-to = هل تريد التحديث إلى { $version }؟
machines-update-one = هل تريد تحديث { $name } إلى { $version }؟
machines-update-one-close = هل تريد تحديث { $name } إلى { $version }؟
machines-update-lock = لا يمكنك استخدام Gasho حتى ينتهي التحديث (دقيقة أو دقيقتان).
machines-update-goes-on = تستمر الجلسات في العمل.
machines-update-app-last = يُعاد فتح Gasho App في النهاية.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = آلات تحديث Gasho App Daemon Senju وكلاء تسجيل الدخول رمز التسجيل
machines-shown-once-connected = تظهر بعد الاتصال بخادم الترحيل.
machines-none = لا توجد آلات بعد
machines-count = { $count ->
    [one] آلة واحدة
    [two] آلتان
    [few] { $count } آلات
    [many] { $count } آلة
   *[other] { $count } آلة
}
machines-lost-relay = لا يمكن الوصول إلى خادم الترحيل
machines-offline = لا يوجد اتصال بخادم الترحيل
machines-db-failing = لا يستطيع خادم الترحيل الكتابة في قاعدة بياناته
machines-does-not-check = لا يبحث خادم الترحيل هذا عن أحدث الإصدارات
machines-lost-note = مرّ أكثر من دقيقتين على إعادة تشغيلها وما زال الوصول إليها غير ممكن. راجع سجل الآلة.
machines-lost-relay-note = مرّ أكثر من دقيقتين على إعادة تشغيله وما زال الوصول إليه غير ممكن. راجع السجل على آلة خادم الترحيل.
machines-db-failed = تتعذّر الكتابة في قاعدة البيانات (hub.db) منذ { $elapsed } (آخر إخفاق: { $ago }). يستمر تحديث الشاشات ويمكنك متابعة العمل، لكن الأحداث والإشعارات والإجراءات لا تُسجَّل خلال ذلك. تحقّق من المساحة الحرة في القرص ومن إمكانية الكتابة في hub.db على آلة خادم الترحيل.
machines-agy-needs-relay = لاستخدامه، حدّث خادم الترحيل إلى الإصدار { $version } أو أحدث
machines-update-relay-title = هل تريد تحديث خادم الترحيل إلى { $version }؟
machines-revert-relay-title = هل تريد إرجاع خادم الترحيل إلى { $version }؟
machines-restart-note = تستمر الجلسات في العمل. أثناء إعادة التشغيل (نحو 10 ثوانٍ)، لا يصل إلى Gasho أي شيء من هذه الآلة.

machines-gassho-on = وضع Gassho مفعّل
machines-gassho-turn-off = إيقاف
machines-gassho-switched-on = تم تفعيل وضع Gassho. لن يظهر في الردود من الرموز التعبيرية سوى 🙏.
machines-gassho-switched-off = تم إيقاف وضع Gassho.
machines-gassho-not-saved = تعذّر حفظ إعداد وضع Gassho. { $error }
