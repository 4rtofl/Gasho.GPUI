# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = بدء جلسة جديدة
clone-launch-note = تبدأ جلسة على خادم عمل، ويمكنك الكتابة إليها من Gasho.
# { $command }: claude --remote-control, in the font of code.
clone-launch-note-claude = يُشغَّل { $command } على خادم عمل. يمكنك الكتابة إليه من Gasho، واستخدامه من التطبيق الرسمي أيضًا.
clone-launch-no-server = لا يوجد خادم عمل يمكنه بدء جلسة. يلزم خادم عمل متصل يمكنه فتح طرفيات للجلسات (انظر السطر الخاص بالطرفية في gasho-daemon doctor).
# Over the field that picks one.
clone-launch-server = خادم العمل
clone-launch-name = الاسم (اختياري)
clone-launch-name-claude = الاسم (اختياري، ويظهر في التطبيق الرسمي)
# In the empty field of the name, as the two after it.
clone-launch-name-by-codex = إن تُرك فارغًا، يختاره Codex
clone-launch-name-by-message = إن تُرك فارغًا، يؤخذ من أول رسالة
clone-launch-name-example = مثال: بحث عن Bobert
clone-launch-agent = الوكيل
# { $name }: an account.
clone-launch-account-default = { $name } (افتراضي)
# The last of the folders to pick from.
clone-launch-other-folder = إدخال مجلد آخر…
clone-launch-folder-example = { "\u2066/home/rg/repos/…\u2069" } (مسار مطلق)
clone-launch-folders-note = تضم القائمة المجلدات التي يثق بها Claude Code والمجلدات التي تحتويها. إذا كان Claude Code لا يثق بمجلد بعد، فستُسأل عن الوثوق به قبل بدء الجلسة فيه.
clone-launch-folders-note-old = تضم القائمة المجلدات التي يثق بها Claude Code بالفعل. لاستخدام مجلد آخر، شغّل claude فيه مرة واحدة في الطرفية وامنحه الثقة.
clone-launch-start = بدء
clone-launch-starting = جارٍ البدء… (حتى 30 ثانية)
# With a warning under it, and the next as its button.
clone-launch-started = بدأت الجلسة.
clone-launch-open = فتح الجلسة

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = لإنشاء المجلدات واستنساخ المستودعات، حدّث gasho-daemon على { $server } إلى الإصدار 0.10.0 أو أحدث.
clone-launch-new-folder = مجلد جديد
clone-launch-from-github = استنساخ من GitHub
clone-launch-new-folder-name = اسم المجلد الذي سيُنشأ داخل المجلد المحدد
clone-launch-make = إنشاء
clone-launch-making = جارٍ الإنشاء…
clone-launch-made = تم إنشاء المجلد وتحديده
clone-launch-not-made = تعذّر إنشاء المجلد.
clone-launch-repo = المستودع (owner/name أو عنوان URL على GitHub)
clone-launch-repo-example = مثال: owner/repo
clone-launch-clone-name = اسم المجلد (اختياري؛ إن تُرك فارغًا، يُستخدم اسم المستودع)
clone-launch-clone-name-empty = أدخل اسمًا للمجلد الذي سيُستنسخ المستودع إليه.
# { $command }: gh repo clone, in the font of code.
clone-launch-clone-note = يُشغَّل { $command } عبر GitHub CLI على { $server }. يلزم تسجيل الدخول إلى gh. تستغرق المستودعات الكبيرة بضع دقائق.
clone-launch-clone = استنساخ
clone-launch-cloning = جارٍ الاستنساخ…
clone-launch-cloned = تم استنساخ { $repo }
clone-launch-pick-made = استخدام هذا المجلد

## Claude Code's question whether to trust the folder

clone-trust-title = لا يثق Claude Code بهذا المجلد بعد
clone-trust-note = إذا وثقت به، فسيتمكن Claude Code من قراءة ملفات هذا المجلد والكتابة فيها ومن تشغيل الأوامر. وتُستخدم أيضًا الإعدادات الموجودة في المجلد (مثل الأذونات والـ hooks في { "\u2066.claude/settings.json\u2069" }). لا تثق إلا بما أنشأته بنفسك وبالمستودعات التي تعرفها جيدًا. يحفظ Claude Code اختيارك، ولن تُسأل مرة أخرى.
clone-trust-warnings = تنبيهات من Claude Code
clone-trust-mcp = إذا احتوى ملف { "\u2066.mcp.json\u2069" } في المجلد على خوادم MCP، فلن يفعّلها Gasho (تبدأ الجلسة وهي معطّلة).
clone-trust-start = الوثوق والبدء

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = أدخل اسم المجلد.
clone-folder-name-spaces = لا يمكن أن يبدأ اسم المجلد أو ينتهي بمسافة.
clone-folder-name-reserved = لا يمكن استخدام هذا الاسم.
clone-folder-name-slash = لا يمكن استخدام / في اسم المجلد.
clone-folder-name-control = لا يمكن استخدام فواصل الأسطر أو أحرف التحكم في اسم المجلد.
clone-folder-name-dash = لا يمكن أن يبدأ الاسم بـ «-».
clone-folder-name-long = اسم المجلد طويل جدًا.
clone-repo-empty = أدخل المستودع المراد استنساخه.
clone-repo-long = اسم المستودع أو عنوان URL الخاص به طويل جدًا.
clone-repo-form = أدخل المستودع بالشكل «owner/name» أو بعنوان URL الخاص به على GitHub.
clone-parent-empty = أدخل المجلد الذي سيُستنسخ المستودع فيه.
clone-parent-not-absolute = أدخل المسار المطلق للمجلد الذي سيُستنسخ المستودع فيه.

## The clone dialog: its box, and the steps under its list

clone-search-repo = المستودع المراد استنساخه (owner/name أو عنوان URL)
clone-search-place = ابحث عن مجلد، أو اكتب مسارًا يبدأ بـ /
clone-search-name = اسم المجلد
clone-step-repo = المستودع
clone-step-place = الموقع
clone-step-name = الاسم
clone-step-clone = الاستنساخ
# In place of the box once the clone has started, as the three after it and clone-failed.
clone-status-cloning = جارٍ الاستنساخ
clone-status-registering = جارٍ الإضافة إلى الشريط الجانبي
clone-status-done = تم
clone-status-not-registered = تعذّرت الإضافة

## Its list where no working server can clone

clone-no-server = لا يوجد خادم عمل يمكنه الاستنساخ
clone-no-server-note = يلزم خادم عمل متصل عليه gasho-daemon بالإصدار 0.10.0 أو أحدث.
# The heading over the working servers.
clone-servers = خوادم العمل
clone-server-old = إصدار gasho-daemon أقدم من 0.10.0

## Its list of the repositories

clone-repos-mine = مستودعاتك على GitHub
clone-repos-loading = جارٍ التحميل
clone-repos-matching = المستودعات المطابقة
clone-repos-no-match = لا توجد مستودعات مطابقة. اكتب owner/name أو عنوان URL لاستنساخه كما هو.
clone-repos-failed = تعذّر جلب مستودعاتك
clone-repos-failed-hint = اكتب owner/name أو عنوان URL لاستنساخه كما هو.
# Under the repository typed.
clone-repo-typed = يُستنسخ ما كتبته كما هو

## Its list of the folders to clone into

clone-place-typed = المجلد الذي كتبته
# Under a folder: why it is offered.
clone-place-repos = { $count ->
    [one] فيه مستودع واحد أضفته
    [two] فيه مستودعان أضفتهما
    [few] فيه { $count } مستودعات أضفتها
    [many] فيه { $count } مستودعًا أضفته
   *[other] فيه { $count } مستودع أضفته
}
clone-place-holder = { $count ->
    [one] فيه مجلد واحد موثوق
    [two] فيه مجلدان موثوقان
    [few] فيه { $count } مجلدات موثوقة
    [many] فيه { $count } مجلدًا موثوقًا
   *[other] فيه { $count } مجلد موثوق
}
clone-place-trusted = مجلد يثق به Claude Code
clone-place-no-match = لا توجد مجلدات مطابقة. اكتب مسارًا يبدأ بـ / للاستنساخ في ذلك المجلد.
# At the right of a working server's name.
clone-place-server-offline = غير متصل، ولا يمكن الاستنساخ الآن
clone-place-server-old = لا يمكن الاستنساخ الآن: إصدار gasho-daemon أقدم من 0.10.0

## Its folder's name

clone-name-at = مكان الاستنساخ
clone-name-does = يُستنسخ { $repo } إلى { $server }
clone-name-taken = هذا المجلد موجود بالفعل. استخدم اسمًا آخر.
clone-name-server-offline = لا يمكن الاستنساخ على { $server } الآن لأنه غير متصل. اختر موقعًا آخر.
clone-name-server-old = لا يمكن الاستنساخ على { $server } الآن لأن إصدار gasho-daemon عليه أقدم من 0.10.0. اختر موقعًا آخر.

## The clone as it goes, and how it ended

# The stage after gh repo clone.
clone-stage-register = الإضافة إلى الشريط الجانبي
clone-stage-wait = قد تستغرق المستودعات الكبيرة ما يصل إلى 10 دقائق. لا يمكن إغلاق هذه النافذة حتى ينتهي الاستنساخ.
clone-done-start = بدء جلسة هنا
# Also before a colon and why.
clone-failed = تعذّر الاستنساخ
# In place of why, as clone-not-registered-unknown.
clone-failed-unknown = تعذّر الاستنساخ.
clone-failed-again = اختيار مستودع آخر
clone-not-registered = تم الاستنساخ، لكن تعذّرت الإضافة
clone-not-registered-unknown = السبب غير معروف.
clone-not-registered-again = إعادة محاولة الإضافة

## The clone whose end is not known: the connection was lost

clone-lost-cloning = ربما لم يكتمل الاستنساخ
clone-lost-cloning-hub = انقطع الاتصال بخادم Gasho أثناء الاستنساخ. ربما ما زال الاستنساخ جاريًا على خادم العمل.
clone-lost-cloning-server = انقطع اتصال خادم العمل بخادم Gasho أثناء الاستنساخ. ربما ما زال الاستنساخ جاريًا على خادم العمل.
# { $register } here and below is app-register-folder-in-panel or app-register-folder-in-menu, a sentence.
clone-lost-cloning-hint = سيظهر هذا المجلد عند انتهاء الاستنساخ. { $register }
clone-lost-cloning-server-hint = سيظهر هذا المجلد عند انتهاء الاستنساخ. انتظر حتى يعود اتصال خادم العمل. { $register }
clone-lost-registering = تم الاستنساخ، لكن ربما لم تكتمل الإضافة
clone-lost-registering-hub = انقطع الاتصال بخادم Gasho أثناء الإضافة.
clone-lost-registering-server = انقطع اتصال خادم العمل بخادم Gasho أثناء الإضافة.
clone-lost-registering-hint = ألا يظهر في قائمة الشريط الجانبي؟ { $register }
clone-lost-registering-server-hint = ألا يظهر في قائمة الشريط الجانبي حتى بعد عودة اتصال خادم العمل؟ { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = تم إنشاء المجلد: { $path }
clone-left-folder-not-made = تعذّر إنشاء المجلد: { $why }
clone-left-cloned = تم الاستنساخ: { $path }
clone-left-not-cloned = تعذّر الاستنساخ: { $why }
clone-left-needs-trust = يسأل Claude Code هل تثق بالمجلد. ابدأ الجلسة مرة أخرى للإجابة.

## The panel that adds a repository, beside the worktrees' title

clone-add = إضافة مستودع
clone-add-search = ابحث، أو اكتب مسارًا يبدأ بـ /
clone-add-from-github = استنساخ من GitHub…
clone-add-offered = مستودعات يمكن إضافتها
clone-add-typed = المجلد الذي كتبته
# Over the repositories added that cannot be read, each with why and the next as its button.
clone-add-unreadable = مستودعات لا يمكن قراءتها
clone-add-unregister = إزالة
# Beside a repository added just now, with the next as its button.
clone-add-done = تمت الإضافة
clone-add-start = بدء جلسة
# Beside a repository added before.
clone-add-registered = مضاف من قبل
# In place of why.
clone-add-failed = تعذّرت الإضافة.
# At the top of the window: the repository { $name } was not added, for { $why }, a sentence.
clone-add-refused = إضافة { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = لا توجد خوادم عمل.
clone-add-none-connected = لا يوجد خادم عمل متصل.
clone-add-server-offline = { $server } غير متصل. يمكنك إضافة المستودعات بعد عودة اتصاله.
clone-add-server-old = إصدار gasho-daemon على { $server } قديم ولا يدعم إضافة المستودعات. حدّث gasho-daemon.
clone-add-offers-old = إصدار gasho-daemon على { $server } قديم ولا يدعم اقتراح المستودعات. حدّث gasho-daemon لرؤية الاقتراحات.
clone-add-no-match =
    لا توجد مستودعات مطابقة.
    اكتب مسارًا يبدأ بـ / لإضافة مجلد غير موجود في القائمة.
clone-add-none-trusted =
    لا توجد مستودعات Git في المجلدات التي يثق بها Claude Code.
    اكتب مسارًا يبدأ بـ / لإضافة مجلد آخر.
clone-add-all-registered =
    أُضيفت كل المستودعات التي عُثر عليها.
    اكتب مسارًا يبدأ بـ / لإضافة مجلد آخر.

## The sidebar's list while it is empty

clone-add-none-yet = لا توجد مستودعات بعد.
clone-add-none-shown = لا توجد مستودعات لعرضها.
