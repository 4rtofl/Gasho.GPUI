# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

# The titles say what the Gasho server says in Japanese. { $session }: a session's name.
app-notification-done = اكتمل رد { $session }
app-notification-error = توقفت { $session } بسبب خطأ
app-notification-question = لدى { $session } سؤال لك
app-notification-plan = { $session } بانتظار موافقتك على الخطة
app-notification-permission = { $session } بانتظار إذنك
app-notification-idle = { $session } جاهزة للإدخال
app-notification-open = فتح

## Before the connection (src/ui/auth.rs)

app-connecting = جارٍ الاتصال بـ gasho-hub…
app-connect-failed = لا يمكن الاتصال بـ gasho-hub
app-connect-failed-note = تحقّق من عنوان URL للخادم، ثم أعد الاتصال.
app-server-url = عنوان URL للخادم
app-reconnect = إعادة الاتصال
app-register-again = إعادة التسجيل
app-register-title = تسجيل هذا الجهاز
app-register-note = لاستخدام Gasho، سجّل هذا الجهاز برمز تسجيل.
app-registration-code = رمز التسجيل
app-device-name = اسم هذا الجهاز
app-code-how = احصل على رمز تسجيل بإحدى الطريقتين التاليتين. يصلح الرمز لمرة واحدة خلال 10 دقائق.
# { $command }: gasho-hub pair.
app-code-by-command = شغّل { $command } على خادم Gasho
app-code-by-device = افتح شاشة «الأجهزة» في Gasho على جهاز مسجّل
app-connects-to = الخادم: { $url }
# Opens the field of the server's URL.
app-change-server = تغيير

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = إصدار خادم Gasho (gasho-hub) أقدم من هذا التطبيق، ولذلك لن تعمل بعض الأشياء كما ينبغي. حدّث خادم Gasho من شاشة «الأجهزة».
app-outdated = إصدار تطبيق GPUI (gasho-gpui) أقدم من خادم Gasho، ولذلك لن تعمل بعض الأشياء كما ينبغي. حدّث تطبيق GPUI.
app-open-devices = فتح شاشة الأجهزة
app-open-releases = فتح إصدارات تطبيق GPUI

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

# Goes back to the home.
app-home = الرئيسية
app-worktree-not-listed = هذا الـ worktree ليس في الشريط الجانبي.
app-worktree-empty = لا توجد جلسات في هذا الـ worktree. ابدأ جلسة جديدة بالزر + على يسار علامات التبويب، أو أعد فتح محادثة سابقة من السجل على اليمين.
app-worktree-of-registered = هذا worktree تابع لمستودع أضفته، ولذلك يبقى في الشريط الجانبي ما دام في قائمة Git.
app-worktree-of-registered-named = هذا worktree تابع لمستودع أضفته ({ $repo })، ولذلك يبقى في الشريط الجانبي ما دام في قائمة Git.
app-worktree-forget = إزالة من الشريط الجانبي
app-session-starting = جارٍ بدء الجلسة. ستظهر بعد قليل.
app-session-not-gasho = لا تُعرض هذه الجلسة لأنها لم تبدأ من Gasho.
app-session-missing = لم يُعثر على هذه الجلسة. إما أنها انتهت، أو أن gasho-daemon على خادم العمل هذا غير متصل.
# { $server }: a working server's name.
app-session-missing-on = لم يُعثر على هذه الجلسة. إما أنها انتهت، أو أن gasho-daemon على { $server } غير متصل.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = البحث في الـ worktrees والجلسات والإجراءات
app-palette-none = لا شيء يطابق «{ $query }»
# What the keys beside each do: ↑↓, Enter and Ctrl+K.
app-palette-move = تنقّل
app-palette-run = تنفيذ
app-palette-toggle = فتح أو إغلاق
# The headings of its rows. No two of them may be the same.
app-palette-actions = الإجراءات
app-palette-pages = الصفحات
app-palette-worktrees = Worktrees
app-palette-sessions = الجلسات
app-palette-open-sidebar = فتح الشريط الجانبي
app-palette-fold-sidebar = طي الشريط الجانبي
app-palette-next = الانتقال إلى الـ worktree التالي
app-palette-no-next = هذا آخر worktree في الشريط الجانبي.
app-palette-previous = الانتقال إلى الـ worktree السابق
app-palette-no-previous = هذا أول worktree في الشريط الجانبي.
app-palette-delete-session = حذف الجلسة المفتوحة…
app-palette-no-session = يتاح عندما تكون هناك جلسة مفتوحة.
app-palette-new-session = جلسة جديدة…
app-palette-repos = إضافة مستودعات أو إزالتها…
app-palette-clone = استنساخ مستودع…
app-palette-settings = الإعدادات
app-palette-accounts = الحسابات
# Beside a worktree given a name: what the name stands in for.
app-palette-branch = الفرع { $branch }
app-palette-folder = المجلد { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = الاسم الجديد
app-new-heading-name = اسم العنوان الجديد
app-heading-name = اسم العنوان
app-filter-conversations = التصفية حسب التوجيه أو السطر الأول
app-search-settings = البحث في الإعدادات
# The code to log in to an account with.
app-login-code = الرمز
# The name of an API connection.
app-api-name = مثال: خادم الاستدلال في الشركة
app-reaction-name = مثال: epic-review
app-folder-name = مثال: my-workspace
app-clone-repo = عنوان URL على GitHub أو owner/name
app-clone-folder = اسم المستودع إن تُرك فارغًا
app-other-answer = إجابة أخرى (بكلماتك)
app-plan-feedback = اكتب ما تريد تغييره، وسيعيد Claude وضع الخطة
# { $agent }: an agent's name.
app-screen-feedback = أخبر { $agent } بسبب الرفض أو بما ينبغي فعله بدلًا من ذلك (اختياري)

## Starting a session (src/launch.rs, src/ui/mod.rs)

# { $server }: a working server's name.
app-agent-needs-model = لاستخدامه، اضبط نموذجًا ومفتاح API في { "\u2066~/.qwen/\u2069" } على { $server }.
app-agent-needs-login = لاستخدامه، شغّل { $command } على { $server }.
app-agent-not-checked = لا يمكن التحقق من حالة { $agent } على { $server }.
# { $action }: what the + does, such as 「この worktree で新しいセッションを起動」.
app-launch-tip = { $action }: { $agent } (انقر بالزر الأيمن أو اضغط مطوّلًا لاختيار وكيل)
app-no-server-launches = لا يوجد خادم عمل يمكنه بدء جلسة.
app-folder-missing = أدخل مجلدًا.
app-launched = بدأت الجلسة
app-launched-warning = بدأت الجلسة ({ $warning })
app-launch-failed = تعذّر بدء الجلسة
app-launch-failed-why = تعذّر بدء الجلسة: { $error }
app-not-launched = تعذّر بدء الجلسة.
# { $worktree }: its name. { $why }: a sentence.
app-not-launched-in = جلسة جديدة في «{ $worktree }»: { $why }
# After what failed: 「起動できませんでした: 理由は不明です」.
app-unknown-reason = السبب غير معروف
# Where cloning says that the folder could not be registered: in Gasho Canary, and in Gasho.
app-register-folder-in-panel = يمكنك إضافة هذا المجلد من «إضافة مستودع» في الشريط الجانبي.
app-register-folder-in-menu = يمكنك إضافة هذا المجلد من «إضافة مستودعات أو إزالتها…» في قائمة التصفية.

## The open session (src/ui/mod.rs)

app-result-lost = انقطع الاتصال قبل وصول النتيجة. إن لم يصل ما أرسلته، فأرسله مرة أخرى.
app-refused = لم يقبله gasho-hub: { $error }
app-send-failed = تعذّر الإرسال
app-send-failed-why = تعذّر الإرسال: { $error }
app-not-sent = تعذّر الإرسال.
# Over the message box, for a prompt sent as the connection was lost.
app-sent-unknown = انقطع الاتصال بخادم Gasho، وقد لا يكون توجيهك قد أُرسل. التوجيه الذي يصل أثناء عمل Claude يظهر في المحادثة بعد انتهاء العمل. إن لم يظهر، فأعده إلى مربع الرسالة وأرسله مرة أخرى.
app-sent-unknown-unread = انقطع الاتصال بخادم Gasho، وقد لا يكون توجيهك قد أُرسل. التوجيه الذي يصل أثناء عمل Claude يظهر في المحادثة بعد انتهاء العمل. مرّر إلى الأعلى لتحميل ما قيل أثناء انقطاع الاتصال. إن لم تجده هناك أيضًا، فأعده إلى مربع الرسالة وأرسله مرة أخرى.
app-hub-connection-lost = انقطع الاتصال بـ gasho-hub.
app-resume-unknown = انقطع الاتصال، وقد لا تكون الجلسة قد استؤنفت.
app-stopped = تمت المقاطعة
app-stop-failed = تعذّرت المقاطعة
app-task-not-stopped = تعذّر الإيقاف.
app-task-stop-failed = تعذّر الإيقاف
app-not-answered = تعذّر إرسال الإجابة.
app-cancel-failed = تعذّر الإلغاء
app-background-not-kept = تعذّر حفظ حالة قائمة الخلفية (مفتوحة أو مطوية). { $error }
app-skills-outdated = إصدار gasho-daemon على خادم العمل هذا قديم ولا يدعم اقتراح المهارات. حدّث gasho-daemon.
app-skills-failed = تعذّر تحميل المهارات: { $error }
# { $error } of the text above, where the reason is not known.
app-skills-not-loaded = السبب غير معروف
app-skills-loading = جارٍ تحميل المهارات…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = لا يمكن إرفاق ملفات في هذه الجلسة.
app-attach-remove = لا يمكن إرفاق ملفات في هذه الجلسة. أزل المرفقات.
# In the OS's window where files are picked.
app-attach-pick = اختيار ملفات لإرفاقها
app-attach-pick-failed = تعذّر فتح نافذة اختيار الملفات: { $error }
app-save-where-failed = تعذّر فتح نافذة الحفظ: { $error }
app-file-saved = تم الحفظ: { $path }
app-file-not-saved = تعذّر الحفظ: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = تعذّر تحميل المحادثات السابقة.
app-history-not-reopened = تعذّرت إعادة فتح المحادثة.
app-history-read-failed = تعذّر تحميل السجل. { $error }
app-history-resume-failed = تعذّر الاستئناف. { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = تعذّر تسجيل الخروج: { $error }
app-not-marked-read = تعذّر التعليم كمقروء: { $error }
# { $worktree }: its name. { $reason } may be app-unknown-reason.
app-worktree-not-moved = تعذّر نقل «{ $worktree }» ({ $reason }).
app-sidebar-not-kept = تعذّر حفظ حالة الشريط الجانبي. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = متاح
app-agent-logged-out = لم يُسجَّل الدخول
app-agent-unknown = تعذّر التحقق من الحالة
app-agy-missing = لم يُعثر على agy (ضعه في PATH، أو حدّد مكانه في GASHO_AGY_BIN)
app-agy-hub-outdated = لاستخدامه، حدّث خادم Gasho إلى الإصدار { $version } أو أحدث

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-done = تم
app-ref-not-planned = غير مخطط له
app-ref-merged = مدمج
app-ref-closed = مغلق
# After the name of who opened it, in bold. { $date }: such as Dec 20, 17:22.
app-ref-issue-opened = · فُتح في { $date }
app-ref-pr-opened = · فُتح في { $date }
app-ref-pr-merged = · أُغلق في { $date }
app-ref-files = { $count ->
    [one] ملف واحد
    [two] ملفان
    [few] { $count } ملفات
    [many] { $count } ملفًا
   *[other] { $count } ملف
}
app-ref-no-changes = لا تغييرات
app-ref-sub-issues = الـ sub-issues: { $done } من { $total }
app-ref-no-sub-issues = لا توجد sub-issues
app-ref-comments = { $count ->
    [one] تعليق واحد
    [two] تعليقان
    [few] { $count } تعليقات
    [many] { $count } تعليقًا
   *[other] { $count } تعليق
}
app-ref-closed-on = أُغلق في { $date }
app-ref-missing = لم يُعثر على { "\u2066" }#{ $number }{ "\u2069" }
app-ref-failed = تعذّر التحميل من GitHub
app-ref-gh-logged-out = لم يُسجَّل الدخول إلى gh على هذه الآلة. للعرض، شغّل gh auth login في الطرفية.
app-ref-rate-limit = بلغ استخدام API الحد. حاول مرة أخرى بعد قليل.
app-ref-gh-missing = الأداة gh غير مثبّتة على هذه الآلة.

## Small parts

# An edge dragged to change a width (src/ui/resize_edge.rs).
app-resize-tip = اسحب لتغيير العرض (انقر نقرًا مزدوجًا لاستعادة العرض الأصلي)
app-undo = تراجع
# What a screen reader says of the badge on the app's icon (src/app_badge.rs).
app-badge = { $count ->
    [one] جلسة واحدة بانتظارك
    [two] جلستان بانتظارك
    [few] { $count } جلسات بانتظارك
    [many] { $count } جلسة بانتظارك
   *[other] { $count } جلسة بانتظارك
}
# What the desktop says of the app (src/app_icon.rs). { $name }: Gasho or Gasho Canary.
app-desktop-comment = التطبيق الأصلي لـ { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = لا يمكن تحديد مكان ملف الإعدادات (اضبط { $variable })
app-config-failed = لا يمكن قراءة ملف الإعدادات أو الكتابة فيه: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = لم يعد تسجيل هذا الجهاز صالحًا. أعد تسجيله.
app-hub-too-old = إصدار gasho-hub هذا قديم جدًا. إصدار البروتوكول فيه هو { $protocol }، وهذا التطبيق يعمل مع الإصدارات من { $from } إلى { $to }.
app-hub-too-new = إصدار تطبيق GPUI هذا قديم جدًا. إصدار البروتوكول في gasho-hub هو { $protocol }، وهذا التطبيق يعمل مع الإصدارات من { $from } إلى { $to }.
app-hub-url = يجب أن يبدأ عنوان URL بـ { "\u2066http://\u2069" } أو { "\u2066https://\u2069" }: { $url }
# { $why } and { $then } are other errors of this list.
app-hub-not-there = لا يستجيب { $url } على أنه gasho-hub ({ $why }). { $then }
# { $url }: the address given, which said that gasho-hub is at { $hub }.
app-hub-not-where-told = العنوان { $hub } الذي يشير إليه { $url } لا يستجيب على أنه gasho-hub ({ $why })
app-hub-no-answer = لا يمكن الاتصال: { $error }
app-hub-unreachable = لا يمكن الاتصال بـ gasho-hub: { $error }
# { $what }: a path, such as /api/health, or gasho-hub. { $status }: such as 502.
app-hub-status = أعاد { $what } الحالة { $status }
app-hub-status-why = أعاد gasho-hub الحالة { $status }: { $why }
app-hub-odd-answer = الرد من { $path } ليس من ردود gasho-hub
app-hub-not-ok = أعاد { $path } القيمة ok: false
app-hub-path-unread = لا يمكن قراءة { $path }: { $error }
app-hub-not-json = الرد من { $path } ليس JSON بالشكل { "\u2066{\"hub\"}\u2069" }
app-hub-not-url = قيمة hub في { $path } ليست عنوان URL: { $value }
app-hub-no-cookie = لا يحتوي رد gasho-hub على ملف تعريف الارتباط gasho_device
app-hub-answer-unread = لا يمكن قراءة الرد: { $error }
app-hub-file-unread = تعذّرت قراءة الملف ({ $status })
app-hub-file-unread-why = تعذّرت قراءة الملف ({ $status }): { $why }
app-hub-file-cut = تعذّرت قراءة الملف كاملًا: { $error }
app-hub-file-too-large = الملف كبير جدًا (الحد: { $limit } MiB)
app-hub-image-failed = تعذّرت قراءة الصورة: { $error }
app-hub-image-unread = تعذّرت قراءة الصورة ({ $status })
app-hub-download-failed = تعذّر تنزيل الملف ({ $status })
app-hub-download-failed-why = تعذّر تنزيل الملف ({ $status }): { $why }
app-hub-save-cut = تعذّر حفظ الملف كاملًا: { $error }
app-hub-save-not-placed = تعذّر وضع الملف في مكان الحفظ: { $error }
app-hub-no-temporary = تعذّر إنشاء ملف مؤقت
app-hub-no-temporary-why = تعذّر إنشاء ملف مؤقت: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = لا يمكن الاتصال بـ { $url }: { $error }
app-ws-cookie = لا يمكن وضع الرمز المميز المحفوظ في ملف تعريف ارتباط
app-ws-no-wait = لا يمكن إعداد انتظار WebSocket: { $error }
app-ws-no-thread = لا يمكن بدء مؤشر ترابط WebSocket: { $error }
app-ws-over = الاتصال بـ gasho-hub مغلق
app-ws-handshake = انتهت مهلة المصافحة
app-ws-ping = لا يستجيب gasho-hub لطلبات ping
app-ws-closed = أغلق gasho-hub الاتصال
app-ws-closed-code = أغلق gasho-hub الاتصال ({ $code })
app-ws-closed-why = أغلق gasho-hub الاتصال ({ $code }: { $reason })
app-ws-kind = لا يمكن الانتظار على هذا النوع من الاتصالات
app-ws-address = لا يمكن العثور على عنوان لـ { $host }
