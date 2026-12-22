# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = الحسابات
# Under the title, on the accounts' screen.
accounts-note = الحسابات على كل خادم عمل: Claude Code وCodex وAntigravity واتصالات API.
accounts-note-two-agents = حسابات Claude Code وCodex على كل خادم عمل.
accounts-no-machines = لا توجد خوادم عمل بعد.
accounts-awaiting-machines = بانتظار قائمة خوادم العمل…
accounts-no-agents = لم يُعثر على Claude Code ولا على Codex.
accounts-agents-untold = لا يبلّغ gasho-daemon هذا عن حالة وكلائه.
accounts-daemon-too-old = لا يدعم gasho-daemon هذا تسجيل الدخول أو تبديل الحسابات من هذه الشاشة. حدّثه لاستخدامهما.
# Over the command that logs in.
accounts-log-in-by-command = لتسجيل الدخول، شغّل هذا الأمر على خادم العمل.
accounts-none = لا توجد حسابات.
# { "+" } is the button by the working server's name.
accounts-none-add = لا توجد حسابات. أضف حسابًا بالزر +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = اتصال API
accounts-how-claude = تسجيل الدخول في المتصفح، ثم لصق الرمز
accounts-how-codex = إدخال رمز الجهاز في المتصفح
accounts-how-antigravity = تسجيل الدخول عبر Google، ثم لصق الرمز
accounts-how-api = تسجيل عنوان URL ونموذج ومفتاح API

## An account

# What an account is called that has no address to call it by; it may be in a sentence.
accounts-home = تسجيل الدخول الموجود على هذه الآلة
accounts-no-address = حساب عنوانه غير معروف
accounts-this-one = هذا الحساب
accounts-state-ready = جاهز للاستخدام
accounts-state-logged-out = لم يُسجَّل الدخول
accounts-state-unchecked = تعذّر التحقق من حالته
accounts-state-unknown = الحالة غير معروفة
accounts-no-limits = ليس ضمن خطط Claude.ai، ولذلك لا حدود لاستخدامه
accounts-reading-usage = جارٍ تحميل الاستخدام…

## The buttons of the list

accounts-add = إضافة حساب
accounts-log-in = تسجيل الدخول
accounts-log-out = تسجيل الخروج
accounts-make-default = تعيين كافتراضي

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] هناك جولة Codex واحدة قيد التشغيل الآن. التبديل يعيد تشغيل Codex، فتتوقف هذه الجولة. هل تريد التبديل رغم ذلك؟
    [two] هناك جولتان من Codex قيد التشغيل الآن. التبديل يعيد تشغيل Codex، فتتوقف هاتان الجولتان. هل تريد التبديل رغم ذلك؟
    [few] هناك { $count } جولات من Codex قيد التشغيل الآن. التبديل يعيد تشغيل Codex، فتتوقف هذه الجولات. هل تريد التبديل رغم ذلك؟
    [many] هناك { $count } جولة من Codex قيد التشغيل الآن. التبديل يعيد تشغيل Codex، فتتوقف هذه الجولات. هل تريد التبديل رغم ذلك؟
   *[other] هناك { $count } جولة من Codex قيد التشغيل الآن. التبديل يعيد تشغيل Codex، فتتوقف هذه الجولات. هل تريد التبديل رغم ذلك؟
}
accounts-ask-log-out = هل تريد تسجيل الخروج من { $name }؟
accounts-ask-log-out-default = هل تريد تسجيل الخروج من { $name }؟ هذا هو الحساب الافتراضي، ولذلك سيعود الافتراضي إلى تسجيل الدخول الموجود على هذه الآلة.
# { $provider }: the kind, such as Claude Code.
accounts-ask-log-out-of = هل تريد تسجيل الخروج من { $name } ({ $provider })؟
# Over the list of the sessions.
accounts-ask-log-out-in-use = تستخدم الجلسات أدناه { $name }. إن سجّلت الخروج، فلن يمكنها المتابعة بهذا الحساب. هل تريد تسجيل الخروج رغم ذلك؟
accounts-ask-remove-api = هل تريد إزالة اتصال API «{ $name }»؟ سيُحذف مفتاحه من هذه الآلة أيضًا.
# Over the list of the sessions.
accounts-ask-remove-api-in-use = تستخدم الجلسات أدناه اتصال API «{ $name }». إن أزلته، فلن يمكنها المتابعة به. هل تريد إزالته رغم ذلك؟
accounts-switch-now = إيقاف وتبديل
accounts-log-out-now = تسجيل الخروج
accounts-remove-now = إزالة

## What was done, under the accounts

accounts-logged-in = تم تسجيل الدخول.
accounts-logged-out = تم تسجيل الخروج من { $name }.
accounts-removed = تمت إزالة { $name }.
accounts-added = تمت إضافة { $name }.
accounts-cvp-on = تم تفعيل CVP لـ { $name }. تُظهر جلسات Opus وSonnet وMythos لهذا الحساب «CVP» بجانب اسم النموذج.
accounts-cvp-off = تم تعطيل CVP لـ { $name }.
accounts-switched = تم التبديل إلى { $name }. ستستخدمه الجلسات الجديدة.
# { $count }: how many of Codex's turns stopped.
accounts-switched-stopped = { $count ->
    [one] تم التبديل إلى { $name }. توقفت جولة Codex واحدة.
    [two] تم التبديل إلى { $name }. توقفت جولتان من Codex.
    [few] تم التبديل إلى { $name }. توقفت { $count } جولات من Codex.
    [many] تم التبديل إلى { $name }. توقفت { $count } جولة من Codex.
   *[other] تم التبديل إلى { $name }. توقفت { $count } جولة من Codex.
}
# { $provider }: the kind it is now the default of, such as Codex.
accounts-default-set = أصبح { $name } الحساب الافتراضي لـ { $provider }. ستستخدمه الجلسات الجديدة.
accounts-default-set-stopped = { $count ->
    [one] أصبح { $name } الحساب الافتراضي لـ { $provider }. توقفت جولة Codex واحدة.
    [two] أصبح { $name } الحساب الافتراضي لـ { $provider }. توقفت جولتان من Codex.
    [few] أصبح { $name } الحساب الافتراضي لـ { $provider }. توقفت { $count } جولات من Codex.
    [many] أصبح { $name } الحساب الافتراضي لـ { $provider }. توقفت { $count } جولة من Codex.
   *[other] أصبح { $name } الحساب الافتراضي لـ { $provider }. توقفت { $count } جولة من Codex.
}
accounts-failed = تعذّر تنفيذ ذلك.

## A login under way

accounts-open-login-page = فتح صفحة تسجيل الدخول
accounts-copy-url = نسخ عنوان URL
accounts-login-page = 1. افتح صفحة تسجيل الدخول وسجّل الدخول.
accounts-login-enter-code = 2. أدخل هذا الرمز في الصفحة.
accounts-login-paste-code = 2. الصق الرمز الذي تعرضه الصفحة بعد تسجيل الدخول.
# In the empty field.
accounts-code = الرمز
accounts-send-code = إرسال
accounts-login-waiting = بانتظار اكتمال تسجيل الدخول…
accounts-cancel-login = إلغاء

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

# { $provider }: Claude Code, Codex or Antigravity.
accounts-add-title = إضافة حساب { $provider }
accounts-add-api-title = تسجيل اتصال API
# { $machine }: the working server's name.
accounts-add-saved-on = سيُحفظ على { $machine }
# { $detail }: the kind and the plan or the model, such as Claude Code · Max.
accounts-add-done = تمت إضافة { $detail }
accounts-step-page = افتح صفحة تسجيل الدخول وسجّل الدخول
accounts-step-google = سجّل الدخول بحساب Google
accounts-step-enter-code = أدخل هذا الرمز في الصفحة
accounts-step-paste-code = الصق الرمز الذي تعرضه الصفحة بعد تسجيل الدخول
accounts-step-paste-code-google = الصق رمز التفويض الذي تعرضه الصفحة
accounts-step-wait = انتظر حتى يكتمل تسجيل الدخول
accounts-login-starting = جارٍ بدء تسجيل الدخول…
accounts-login-again = البدء من جديد
accounts-login-not-started = تعذّر بدء تسجيل الدخول.
accounts-code-refused = لم يُقبل الرمز.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = عنوان URL لواجهة API متوافقة مع Anthropic
accounts-api-model = اسم النموذج
accounts-api-context = السياق (اختياري)
accounts-api-key = مفتاح API
accounts-api-key-note = يُحفظ على خادم العمل هذا فقط، ولا يحتفظ به خادم Gasho.
accounts-api-key-show = إظهار المفتاح
accounts-api-key-hide = إخفاء المفتاح
accounts-api-name-wrong = يجب أن يكون طول الاسم من 1 إلى { $max } من الأحرف، دون أحرف تحكم.
accounts-api-model-wrong = يجب أن يكون طول اسم النموذج من 1 إلى { $max } من الأحرف، دون أحرف تحكم.
accounts-api-context-wrong = يجب أن يكون السياق من 1 إلى { $max } من الرموز (tokens).
accounts-api-key-wrong = يجب أن يكون مفتاح API سطرًا واحدًا طوله من 1 إلى { $max } بايت، دون مسافات أو أحرف تحكم.
accounts-api-url-wrong = عنوان URL غير صالح.
accounts-api-url-scheme = يجب أن يبدأ عنوان URL بـ { "\u2066https://\u2069" } أو { "\u2066http://\u2069" }.
accounts-api-url-login = لا يمكن أن يحتوي عنوان URL على اسم مستخدم أو كلمة مرور.
accounts-api-url-far = لا يصلح عنوان http إلا لهذه الآلة أو لعنوان خاص أو لعنوان Tailscale. استخدم https لما سوى ذلك.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = تبديل الحساب
accounts-switch-about = تُوقَف هذه الجلسة مؤقتًا ثم تُستأنف المحادثة نفسها بالحساب الذي تختاره. ستُفقد ذاكرة التوجيه المؤقتة، ولذلك سيستغرق الرد التالي وقتًا أطول ويستهلك قدرًا أكبر من الحد.
accounts-switch-about-paused = هذه الجلسة متوقفة مؤقتًا. ستستخدم الحساب الذي تختاره عند استئنافها.
accounts-switch-current = الحساب الحالي: { $name }
accounts-switch-run = تبديل
accounts-switch-running = جارٍ التبديل…
accounts-switch-failed = تعذّر تبديل الحساب.
# Why the session cannot be switched, in the words gasho-daemon refuses with.
accounts-switch-not-claude = لا يمكن تبديل الحساب إلا في جلسات Claude Code.
accounts-switch-api-stays = لا يمكن نقل محادثة تعمل على اتصال API إلى حساب آخر (كي لا يُرسل محتواها إلى خدمة أخرى).
accounts-switch-in-turn = لا يمكن تبديل الحساب أثناء جولة. بدّل بعد أن تصبح الجلسة جاهزة للإدخال.
accounts-switch-input-waits = هناك توجيه ينتظر دوره للإرسال. بدّل بعد إرساله وبعد أن تصبح الجلسة جاهزة للإدخال.
accounts-switch-background = هناك عمل قيد التشغيل في الخلفية. بدّل بعد انتهائه أو إيقافه.
accounts-switch-no-target = لا يوجد حساب للتبديل إليه. سجّل الدخول من شاشة «الحسابات».
