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

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = إضافة تعليق
browser-comment-end = إنهاء (Esc)
browser-comment-hint = اكتب تعليقًا
browser-comment-post-now = نشر فوري
browser-comment-post = نشر
browser-comment-put = إضافة
browser-comment-delete = حذف
browser-comment-maybe-sent = قد لا يكون قد أُرسل
browser-comments-show = عرض قائمة التعليقات
browser-comments-hide = إغلاق قائمة التعليقات
browser-comments-post-all = نشر كل التعليقات
browser-comments-post-all-now = نشر الكل
browser-comments-count = { $count ->
    [one] تعليق واحد
    [two] تعليقان
    [few] { $count } تعليقات
    [many] { $count } تعليقًا
   *[other] { $count } تعليق
}
browser-comments-none = لا توجد تعليقات.
browser-comments-not-sent = تعذّر إرسال التعليقات
browser-comments-not-sent-why = تعذّر إرسال التعليقات. { $why }
browser-session-takes-none = لا يمكن الإرسال إلى هذه الجلسة الآن.
browser-comments-answer-first = أجب عن السؤال أو طلب الإذن أولًا، ثم انشر التعليقات.
browser-comments-too-long = الحد الأقصى للإرسال دفعة واحدة هو { $max } حرف. احذف بعض التعليقات أو اختصرها.
browser-comment-post-now-not-kept = تعذّر حفظ إعداد «نشر فوري». { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = إرفاق لقطة للصفحة بالمحادثة
browser-console-attach = إرفاق بالمحادثة
browser-console-errors = { $count ->
    [one] وحدة التحكم (خطأ واحد)
    [two] وحدة التحكم (خطآن)
    [few] وحدة التحكم ({ $count } أخطاء)
    [many] وحدة التحكم ({ $count } خطأً)
   *[other] وحدة التحكم ({ $count } خطأ)
}
browser-console-empty = لا يوجد شيء هنا بعد.

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = مسح ملفات تعريف الارتباط والبيانات المحفوظة؟
browser-data-note = سيتم تسجيل خروجك من المواقع المفتوحة في متصفح الجلسة «{ $session }».
browser-data-clear-now = مسح
browser-data-clearing = جارٍ المسح…
browser-data-not-open = المتصفح غير مفتوح.
