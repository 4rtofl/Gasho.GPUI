# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = بدء
setup-method = طريقة الإعداد
setup-method-note = يمكنك إجراء إعداد الخادم في أي وقت.
setup-quick = الإعداد السريع
setup-quick-note-mac = يُعدّ Gasho على جهاز Mac هذا.
setup-quick-note-pc = يُعدّ Gasho على جهاز الكمبيوتر هذا.
setup-servers = إعداد الخادم
setup-servers-note = يتصل بخوادمك عبر SSH ويُعدّ Gasho عليها.
setup-have-server = لديك خادم Gasho بالفعل؟
setup-daemon-stopped = { "\u200F" }Daemon متوقف
setup-daemon-not-ready = تعذّر تجهيز Daemon.
setup-back = العودة إلى الإعداد

## The machines

setup-step-machines = الآلات
setup-step-software = البرامج المرافقة
setup-machines-title = الآلات التي ستشغّل الوكلاء
setup-machines-note = أضف عبر SSH الآلات التي سيعمل عليها الوكلاء.
setup-machines-none = لم يُعثر على آلات سبق الاتصال بها.
setup-machine-add = إضافة آلة
setup-os-unknown = نظام تشغيل غير معروف
setup-connecting = جارٍ الاتصال
setup-ssh-unreachable = لا يمكن الاتصال بـ { $host }. تحقق من العنوان ومن أن خادم SSH يعمل هناك.
setup-next = التالي

## Adding a machine

setup-add-title = إضافة آلة
setup-add-name = الاسم المعروض
setup-add-host = اسم المضيف
setup-add-more = إعدادات متقدمة
setup-add-port = المنفذ (اختياري)
setup-add = إضافة
setup-add-required = أدخل الاسم المعروض واسم المضيف.
setup-port-invalid = أدخل رقم منفذ من 1 إلى 65535.
setup-add-already = سبقت إضافة { $host }.

## Editing how a machine is connected to

setup-edit = تعديل الاتصال
setup-edit-user = اسم المستخدم
setup-edit-address = عنوان الآلة
setup-edit-port = المنفذ
setup-edit-rejoins = عند الحفظ، يُعاد الاتصال بالبيانات الجديدة.
setup-edit-required = أدخل اسم المستخدم وعنوان الآلة.
setup-edit-listed = { $host } موجود في القائمة بالفعل.

## Connecting to a machine

setup-connect-title = الاتصال بالآلة
setup-ssh-going = جارٍ الاتصال عبر SSH…
setup-trust = لم يسبق الاتصال بهذه الآلة. تحقق من بصمتها. هل تريد متابعة الاتصال؟
setup-trust-yes = نعم
setup-trust-no = لا
setup-checking = جارٍ التحقق
setup-print-write = إدخال البصمة
setup-print-label = البصمة التي وجدتها على الآلة
setup-print-match = مقارنة واتصال
setup-print-required = أدخل البصمة.
setup-print-differs = البصمتان غير متطابقتين.
setup-password = كلمة المرور
setup-connect = اتصال
setup-password-required = أدخل كلمة المرور.
setup-password-wrong = كلمة المرور غير صحيحة. أدخلها مرة أخرى.
setup-refused = تعذّر الاتصال بمفتاح SSH، ولا تسمح الآلة بالدخول بكلمة مرور.
setup-refused-mac = سجّل المفتاح العام لجهاز Mac هذا على الآلة، ثم اتصل مرة أخرى.
setup-refused-pc = سجّل المفتاح العام لجهاز الكمبيوتر هذا على الآلة، ثم اتصل مرة أخرى.

## What is to be installed, before it is

setup-confirm-title = تأكيد التثبيت
setup-confirm-daemon = الآلات التي سيُثبَّت عليها Daemon
setup-confirm-daemon-note = تطبيق Daemon يعمل باستمرار كي يتمكن Gasho من التحكم في الوكلاء.
setup-confirm-windows = لا يمكن تثبيت Daemon عبر SSH على آلات Windows.
setup-relay = خادم الترحيل
setup-relay-note = يحتاج Gasho إلى خادم ترحيل يربط Daemon على كل الآلات.
setup-relay-windows = على آلات Windows يُثبَّت خادم الترحيل يدويًا. افتح هذا الملف على الآلة التي اخترتها. ولكي تتصل بها الآلات الأخرى، اسمح بمنفذ TCP رقم 7742 في جدار حماية Windows عليها.
setup-relay-windows-off = خادم الترحيل لا يعمل على { $machine }. افتح الملف الذي نزّلته على تلك الآلة، ثم أعد المحاولة.
setup-relay-best = موصى به
setup-relay-find = البحث عن آلة
setup-relay-none = لم يُعثر على آلات.
setup-install = تثبيت
setup-terminal-run = شغّل الأمر التالي في الطرفية على { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = تثبيت البرامج المرافقة
setup-software-none = يلزم واحد على الأقل من Claude Code وCodex وAntigravity وQwen Code.
setup-install-all = تثبيت على الكل
setup-login = تسجيل الدخول
setup-git-set = إعداد
setup-choose-machine = اختيار آلة لـ { $product }
setup-do-install = تثبيت على { $machine }
setup-do-login = تسجيل الدخول على { $machine }
setup-do-git = إعداد على { $machine }
setup-waiting = في الانتظار
setup-installing = جارٍ التثبيت
setup-failed = فشل
setup-logged-in = تم تسجيل الدخول
setup-git-done = تم الإعداد
setup-optional = اختياري
setup-left = { $count ->
    [one] بقيت آلة واحدة
    [two] بقيت آلتان
    [few] بقيت { $count } آلات
    [many] بقيت { $count } آلة
   *[other] بقيت { $count } آلة
}
setup-installing-on = جارٍ التثبيت على { $machines }
setup-core-installing = جارٍ تثبيت خادم الترحيل وDaemon
setup-not-installed = تعذّر التثبيت على { $machine }: { $product }
setup-relay-unreachable = لا يمكن الاتصال بـ { $host }. تحقق من العنوان ومن أن خادم الترحيل يعمل.
setup-relay-shut-out = لا يقبل خادم الترحيل على { $host } الاتصالات من Tailscale. أضف { "\u2066GASHO_ALLOW_NETS=lan,tailscale\u2069" } إلى { "\u2066~/.config/gasho/hub.env\u2069" } على تلك الآلة، ثم أعد تشغيل gasho-hub.
setup-relay-another = { $server } ليس خادم الترحيل الذي اخترته. تحقق من العنوان.
setup-daemon-left = تعذّر إلغاء تسجيل Daemon على { $machine }. يجب إيقاف Daemon من الطرفية هناك.
setup-open = فتح Gasho
setup-quick-title-mac = { "\u200F" }Gasho على جهاز Mac هذا
setup-quick-title-pc = { "\u200F" }Gasho على جهاز الكمبيوتر هذا
setup-quick-installing-mac = جارٍ التثبيت على جهاز Mac هذا
setup-quick-installing-pc = جارٍ التثبيت على جهاز الكمبيوتر هذا
setup-quick-agent = تثبيت وكيل
setup-quick-failed = { $count ->
    [zero] لم يتعذّر تثبيت أي عنصر
    [one] تعذّر تثبيت عنصر واحد
    [two] تعذّر تثبيت عنصرين
    [few] تعذّر تثبيت { $count } عناصر
    [many] تعذّر تثبيت { $count } عنصرًا
   *[other] تعذّر تثبيت { $count } عنصر
}

## The terms agreed to before a product is installed

setup-terms-title = تثبيت { $product }
setup-terms-note = يعني التثبيت موافقتك على الشروط التالية.
setup-terms-on = التثبيت على: { $machines }
setup-terms-use = شروط الاستخدام
setup-terms-commercial = شروط الاستخدام التجاري
setup-terms-consumer = شروط المستهلكين
setup-terms-open = فتح { $terms } ({ $maker })
setup-agree = موافقة وتثبيت

## Logging in, and Git

setup-login-title = تسجيل الدخول إلى { $product } على { $machine }
setup-quick-login = تسجيل الدخول إلى { $product }
setup-login-next = بعد ذلك، ستسجّل الدخول على { $machines }.
setup-git-title = إعداد Git
setup-git-note = يُسجَّل هذا الاسم وعنوان البريد الإلكتروني في إيداعاتك.
setup-git-on = الآلات: { $machines }
setup-git-name = الاسم
setup-git-email = عنوان البريد الإلكتروني
setup-git-required = أدخل الاسم وعنوان البريد الإلكتروني.
setup-git-email-invalid = تحقق من صيغة عنوان البريد الإلكتروني.

## The server the person has already

setup-hub-title = الاتصال بخادم الترحيل
setup-hub-address = عنوان خادم الترحيل
setup-hub-required = أدخل عنوان خادم الترحيل.
setup-hub-invalid = تحقق من صيغة العنوان.
