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
# What a desktop notification says under the session’s name.
app-notice-done = اكتمل الرد
app-notice-permission = بانتظارك
app-notice-idle = جاهزة للإدخال
app-notice-error = توقفت بسبب خطأ
app-notification-open = فتح

## Before the connection (src/ui/auth.rs)

app-connecting = جارٍ الاتصال بخادم Gasho…
app-connect-failed = لا يمكن الاتصال بخادم Gasho
app-connect-failed-note = تجري إعادة المحاولة تلقائيًا. إذا غيّرت عنوان URL، فاضغط «إعادة الاتصال».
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
# Over the page too: a list the Gasho server sent could not be read. An earlier one stays in the first, and nothing in
# the second.
app-list-unread-newer = تعذّرت قراءة القائمة الجديدة من خادم Gasho (gasho-hub). تُعرض القائمة السابقة، ولذلك بعض ما فيها قديم.
app-list-unread-first = تعذّرت قراءة القائمة من خادم Gasho (gasho-hub)، ولذلك لا يمكن عرض خوادم العمل والجلسات.
# { $told }: one of the two above.
app-list-unread-update = { $told } حدّث تطبيق GPUI وخادم Gasho إلى أحدث إصدار.
# In place of the list.
app-list-unread = تعذّرت قراءة القائمة.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

# Where the app can't replace itself: as it was installed by a package manager, for one.
app-update-by-hand = يتوفر الإصدار { $version }. حدّث التطبيق بالطريقة نفسها التي ثُبّت بها.
app-update-by-package = يتوفر الإصدار { $version }. حدّث التطبيق بتشغيل هذا الأمر.
app-update-move-app = يتوفر الإصدار { $version }. للتحديث من هنا، انقل { "\u2066" }{ $app }.app{ "\u2069" } إلى مجلد التطبيقات ثم أعد فتحه.
app-update-downloading = جارٍ تنزيل الإصدار { $version } ({ "\u2066" }{ $percent }%{ "\u2069" })
app-update-checking = جارٍ التحقق من الإصدار { $version }…
# Drawn with the button app-update-leave.
app-update-ready = الإصدار { $version } جاهز. عند إعادة الفتح، تُفقد النصوص التي لم تُرسل.
app-update-ready-unsaved = الإصدار { $version } جاهز. عند إعادة الفتح، تُفقد النصوص التي لم تُرسل وتغييرات الملفات التي لم تُحفظ.
app-update-leave = إعادة الفتح
app-update-leaving = جارٍ إعادة الفتح بالإصدار { $version }…
# { $why }: one of the errors of the app's own updates, below. Drawn with the button app-update-again.
app-update-failed = تعذّر التحديث إلى الإصدار { $version }. { $why }.
app-update-again = إعادة المحاولة
app-update-open-release = فتح صفحة الإصدار
# Once the app is open again. { $version }: the one that did not go through. { $this }: the one that is open.
app-update-did-not-start = لم يبدأ الإصدار { $version } بالعمل، ولذلك أُعيد التطبيق إلى الإصدار { $this }.
app-update-not-put = تعذّر استبدال التطبيق بالإصدار { $version }، ولذلك أُعيد فتحه بالإصدار { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

# Goes back to the home.
app-home = الرئيسية
app-worktree-not-listed = هذا الـ worktree ليس في الشريط الجانبي.
app-worktree-empty = لا توجد جلسات في هذا الـ worktree. ابدأ جلسة جديدة بالزر + على يسار علامات التبويب، أو أعد فتح محادثة سابقة من السجل على اليمين.
app-worktree-empty-without-tabs = لا توجد جلسات في هذا الـ worktree. ابدأ جلسة جديدة، أو أعد فتح محادثة سابقة من السجل على يمين الصف أعلاه.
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
# In place of the worktrees', while the sidebar lists the sessions under a plugin's categories.
app-palette-next-session = الانتقال إلى الجلسة التالية
app-palette-no-next-session = هذه آخر جلسة في الشريط الجانبي.
app-palette-previous-session = الانتقال إلى الجلسة السابقة
app-palette-no-previous-session = هذه أول جلسة في الشريط الجانبي.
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
app-folder-missing = أدخل مجلدًا.
app-launched = بدأت الجلسة
app-launched-warning = بدأت الجلسة ({ $warning })
app-not-launched = تعذّر بدء الجلسة.
# { $worktree }: its name. { $why }: a sentence.
app-not-launched-in = جلسة جديدة في «{ $worktree }»: { $why }
# After what failed: 「起動できませんでした: 理由は不明です」.
app-unknown-reason = السبب غير معروف
# Where cloning says that the folder could not be registered: in Gasho Canary, and in Gasho.
app-register-folder-in-panel = يمكنك إضافة هذا المجلد من «إضافة مستودع» في الشريط الجانبي.
app-register-folder-in-menu = يمكنك إضافة هذا المجلد من «إضافة مستودعات أو إزالتها…» في قائمة التصفية.

## The open session (src/ui/mod.rs)

app-send-failed = تعذّر الإرسال
app-not-sent = تعذّر الإرسال.
app-task-not-stopped = تعذّر الإيقاف.
app-not-answered = تعذّر إرسال الإجابة.
app-cancel-failed = تعذّر الإلغاء.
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

## Told over the page (src/ui/mod.rs)

app-log-out-failed = تعذّر تسجيل الخروج: { $error }
# { $worktree }: its name. { $reason } may be app-unknown-reason.
app-worktree-not-moved = تعذّر نقل { $worktrees } ({ $reason }).
# The { $worktrees } above: the first of them, and one after others.
app-worktree-not-moved-first = { "\u200F" }«{ $worktree }»
app-worktree-not-moved-next = { "\u200F" }{ $worktrees }، «{ $worktree }»
app-sidebar-not-kept = تعذّر حفظ حالة الشريط الجانبي. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = متاح
app-agent-logged-out = لم يُسجَّل الدخول
app-agent-unknown = تعذّر التحقق من الحالة
app-agy-missing = لم يُعثر على agy (ضعه في PATH، أو حدّد مكانه في GASHO_AGY_BIN)
app-agy-hub-outdated = لاستخدامه، حدّث خادم Gasho إلى الإصدار { $version } أو أحدث

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = مفتوح
app-ref-draft = مسودة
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
# { $why }: why, as a sentence.
app-settings-not-kept = تعذّر حفظ الإعدادات. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = هذا الجهاز غير مسجَّل.
app-hub-shuts-out = لا يسمح خادم Gasho بالاتصالات من شبكة هذا الجهاز. تحقق من إعدادات الخادم (GASHO_ALLOW_NETS)، أو استخدم عنوان URL يبدأ بـ { "\u2066https://\u2069" }.
app-hub-too-old = إصدار gasho-hub هذا قديم جدًا. إصدار البروتوكول فيه هو { $protocol }، وهذا التطبيق يعمل مع الإصدارات من { $from } إلى { $to }.
app-hub-too-new = إصدار تطبيق GPUI هذا قديم جدًا. إصدار البروتوكول في gasho-hub هو { $protocol }، وهذا التطبيق يعمل مع الإصدارات من { $from } إلى { $to }.
app-hub-url = يجب أن يبدأ عنوان URL بـ { "\u2066http://\u2069" } أو { "\u2066https://\u2069" }: { $url }
# { $why } and { $then } are other errors of this list.
app-hub-not-there = لا يستجيب { $url } على أنه خادم Gasho ({ $why }). { $then }
# { $url }: the address given, which said that gasho-hub is at { $hub }.
app-hub-not-where-told = العنوان { $hub } الذي يشير إليه { $url } لا يستجيب على أنه خادم Gasho ({ $why })
app-hub-unreachable = لا يمكن الاتصال بخادم Gasho.
# { $what }: a path, such as /api/health, or gasho-hub. { $status }: such as 502.
app-hub-status = أعاد { $path } الحالة { $status }
app-hub-status-alone = أعاد خادم Gasho الحالة { $status }
app-hub-status-why = أعاد خادم Gasho الحالة { $status }: { $why }
app-hub-odd-answer = الرد من { $path } ليس من ردود خادم Gasho
app-hub-not-ok = أعاد { $path } القيمة ok: false
app-hub-not-json = الرد من { $path } ليس JSON بالشكل { "\u2066{\"hub\"}\u2069" }
app-hub-not-url = قيمة hub في { $path } ليست عنوان URL: { $value }
# { $path }: such as /.well-known/gasho.json, by which the server at the saved URL says where it is now.
app-hub-redirect-not-followed = لا ينتقل التطبيق تلقائيًا إلى العنوان الذي يحوّل إليه { $path }. إن نقلت الخادم، فسجّل هذا الجهاز مرة أخرى بعنوان URL الجديد.
app-hub-not-followed = لا ينتقل التطبيق تلقائيًا إلى { $hub } الذي يشير إليه { $path }. إن نقلت الخادم، فسجّل هذا الجهاز مرة أخرى بعنوان URL الجديد.
app-hub-no-cookie = لا يحتوي رد خادم Gasho على ملف تعريف الارتباط gasho_device
# Why this device could not be registered.
app-hub-refused-too-often = محاولات كثيرة جدًا. انتظر بضع دقائق، ثم أدخل الرمز مرة أخرى.
app-hub-refused-code = الرمز غير صحيح، أو سبق استخدامه، أو انتهت صلاحيته.
app-hub-refused = خطأ ({ $status }): { $why }
app-hub-answer-unread = لا يمكن قراءة الرد: { $error }
app-hub-file-unread = تعذّرت قراءة الملف ({ $status })
app-hub-file-unread-why = تعذّرت قراءة الملف ({ $status }): { $why }
app-hub-file-cut = تعذّرت قراءة الملف كاملًا: { $error }
app-hub-file-cut-or-changed = انقطع الاتصال في منتصف القراءة، أو تغيّر الملف أثناءها
app-hub-file-size-unknown = تعذّرت معرفة حجم الملف
app-hub-file-refused = تعذّرت على خادم العمل قراءة هذا الملف (403)
app-hub-file-gone = الملف غير موجود (حُذف أو نُقل)
app-hub-file-offline = تعذّرت قراءة الملف لأن خادم العمل غير متصل (503)
app-hub-file-no-answer = لم يستجب خادم العمل (504)
app-hub-file-too-large = الملف كبير جدًا (الحد: { $limit } MiB)
app-hub-image-failed = تعذّرت قراءة الصورة: { $error }
app-hub-image-unread = تعذّرت قراءة الصورة ({ $status })
app-hub-download-failed = تعذّر تنزيل الملف ({ $status })
app-hub-download-failed-why = تعذّر تنزيل الملف ({ $status }): { $why }
app-hub-save-cut = تعذّر حفظ الملف كاملًا: { $error }
app-hub-save-not-placed = تعذّر وضع الملف في مكان الحفظ: { $error }
app-hub-no-temporary = تعذّر إنشاء ملف مؤقت
app-hub-no-temporary-why = تعذّر إنشاء ملف مؤقت: { $error }
app-hub-no-connection = لا يمكن الاتصال بـ gasho-hub: { $error }
# The component: of a plugin, the part of it that runs in the app.
app-hub-component-refused = تعذّر تنزيل الـ component ({ $status })
app-hub-component-refused-why = تعذّر تنزيل الـ component ({ $status }): { $why }
app-hub-component-failed = تعذّر تنزيل الـ component: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = هناك تحديث آخر قيد التنفيذ. انتظر حتى ينتهي.
# Of where the app's releases are downloaded from.
app-update-unreachable = لا يمكن الاتصال بموقع التنزيل: { $error }
app-update-status = أعاد موقع التنزيل الحالة { $status }
app-update-answer-unread = لا يمكن قراءة رد موقع التنزيل: { $error }
app-update-cut = انقطع التنزيل قبل اكتماله: { $error }
app-update-no-folder = لا يمكن إنشاء مجلد للتحديث: { $error }
app-update-no-lock = لا يمكن الحصول على قفل التحديث: { $error }
app-update-not-written = لا يمكن حفظ ما تم تنزيله: { $error }
# { $file }: the archive's name. { $came }, { $told }: numbers of bytes.
app-update-wrong-size = حجم { $file } هو { $came } بايت، لكنه على موقع التنزيل { $told } بايت
app-update-wrong-sha256 = قيمة SHA-256 للملف { $file } لا تطابق القيمة على موقع التنزيل
# { $error }: such as app-update-bad-path.
app-update-not-unpacked = لا يمكن فك ضغط { $file }: { $error }
app-update-bad-path = في الأرشيف رابط، أو مسار يؤدي إلى خارجه: { $path }
app-update-without-app = لا يحتوي { $file } على هذا التطبيق
app-update-no-program = لا يوجد في الأرشيف ملف تنفيذي يمكن تشغيله
app-update-not-run = لا يمكن تشغيل الإصدار الجديد: { $error }
app-update-run-failed = لا يمكن تشغيل الإصدار الجديد ({ $status })
# The new version is asked which app it is, and of which version.
app-update-says-nothing = لا يوضّح الإصدار الجديد إلى أي تطبيق ينتمي
app-update-says-unread = لا يمكن قراءة رد الإصدار الجديد
# { $found }, { $told }: an app's id and its version, such as gasho-gpui 1.2.3.
app-update-other-app = محتوى الأرشيف هو { $found }، وليس { $told }
app-update-not-started = لا يمكن بدء عملية التحديث: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = لا يمكن الاتصال بـ { $url }: { $error }
app-ws-cookie = لا يمكن وضع الرمز المميز المحفوظ في ملف تعريف ارتباط
app-ws-no-wait = لا يمكن إعداد انتظار WebSocket: { $error }
app-ws-no-thread = لا يمكن بدء مؤشر ترابط WebSocket: { $error }
app-ws-handshake = انتهت مهلة المصافحة
app-ws-ping = لا يستجيب gasho-hub لطلبات ping
app-ws-closed = أغلق gasho-hub الاتصال
app-ws-closed-code = أغلق gasho-hub الاتصال ({ $code })
app-ws-closed-why = أغلق gasho-hub الاتصال ({ $code }: { $reason })
app-ws-cut = انقطع الاتصال بـ gasho-hub
app-ws-kind = لا يمكن الانتظار على هذا النوع من الاتصالات
app-ws-address = لا يمكن العثور على عنوان لـ { $host }
app-ws-full = تعذّر الإرسال لأن gasho-hub لا يستقبل الرسائل
app-ws-too-large = تعذّر إرسال الرسالة لأنها كبيرة جدًا

## Errors of the page the app is in, on the web (src/web_host.rs)

# gashoHost: what the page gives the app, by its name in JavaScript.
app-page-no-host = لا يوجد gashoHost في الصفحة
# { $page }: a number, or common-unknown.
app-page-version = إصدارا gashoHost غير متطابقين (الصفحة: { $page }، هذا التطبيق: { $app })
app-page-stopped = توقف التطبيق: { $error }
app-page-no-reason = لم تذكر الصفحة سببًا
app-page-no-answer = لم تستجب الصفحة
app-direct-registers-both = يُسجَّل أيضًا gasho-daemon على هذه الآلة، وتبقى العناوين والإعدادات كما هي.
app-direct-back = الاستخدام دون تسجيل
app-direct-moved = سُجّل gasho-daemon على هذه الآلة في خادم Gasho. يمكن المتابعة من حيث توقّف العمل بعد تسجيل هذا الجهاز أيضًا.
app-direct-not-registered = تعذّر تسجيل gasho-daemon على هذه الآلة: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = لم يوفّر تطبيق Android مضيفًا
