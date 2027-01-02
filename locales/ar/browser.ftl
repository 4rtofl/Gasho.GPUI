# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = فتح IntegratedBrowser
browser-close = إغلاق IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = علامة تبويب جديدة
browser-close-tab = إغلاق علامة التبويب
browser-widen = توسيع فوق المحادثة
browser-put-beside = إعادة إلى جانب المحادثة
browser-go-forward = التالي
browser-stop-loading = إيقاف
browser-more-actions = المزيد
browser-address-hint = عنوان URL أو رقم منفذ

## The menu

browser-page-width = عرض الصفحة
browser-width-of-panel = عرض اللوحة
browser-width-of-tablet = جهاز لوحي
browser-width-of-phone = هاتف
browser-open-in-default = فتح في المتصفح الافتراضي
browser-clear-site-data = مسح ملفات تعريف الارتباط والبيانات المحفوظة

## The pages offered

browser-ports = المنافذ المستخدمة
browser-ports-of = المنافذ المستخدمة على { $server }
browser-recent-pages = الصفحات الأخيرة

## Why there is no page

browser-starting = جارٍ فتح المتصفح…
browser-not-opened = تعذّر فتح المتصفح
browser-no-chromium = لا يوجد Chromium
browser-needs-chromium = لاستخدام المتصفح، يجب تنزيل Chromium على { $server }.
browser-fetch-chromium = تنزيل Chromium
browser-fetching-chromium = جارٍ تنزيل Chromium
browser-unreachable = يتعذّر الاتصال بـ { $place }
browser-port-unused = لا يوجد على { $server } أي برنامج يستمع على هذا المنفذ.
browser-open-place = فتح { $place }
browser-reconnecting = جارٍ إعادة الاتصال بخادم Gasho…
browser-server-unknown = لا تتوفر معلومات عن خادم العمل هذا.
browser-old-daemon = إصدار gasho-daemon على خادم العمل هذا قديم ولا يستطيع فتح المتصفح. حدّث gasho-daemon.
browser-session-gone = هذه الجلسة غير موجودة على خادم العمل.

## Errors

browser-only-web = لا يمكن فتح سوى عناوين http وhttps.
browser-address-unreadable = تتعذّر قراءة هذا العنوان.
browser-address-too-long = هذا العنوان أطول من اللازم.
browser-not-copied = تعذّر النسخ. { $error }
browser-copied-in-part = النص المحدد طويل، لذلك نُسخ أول 100,000 حرف منه فقط.
browser-paste-too-long = النص المراد لصقه أطول من اللازم (الحد الأقصى { "\u2066" }64 KB{ "\u2069" }).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] يظهر الخيار الأول فقط
    [two] يظهر أول خيارين فقط
    [few] يظهر أول { $count } خيارات فقط
    [many] يظهر أول { $count } خيارًا فقط
   *[other] يظهر أول { $count } خيار فقط
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = مسح ملفات تعريف الارتباط والبيانات المحفوظة؟
browser-data-note = سيتم تسجيل خروجك من المواقع المفتوحة في متصفح الجلسة «{ $session }».
browser-data-clear-now = مسح
browser-data-clearing = جارٍ المسح…
browser-data-not-open = المتصفح غير مفتوح.
