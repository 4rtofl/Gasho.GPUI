# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = الإعدادات
# Under 「設定を探す」, where what was typed finds nothing.
settings-none-found = لا توجد إعدادات مطابقة.
# Over the agents, each with the model and Effort its new sessions start with.
settings-agents-heading = الإعدادات الافتراضية للجلسات الجديدة
# The heading over 「既定」 and 「オーケストレーション」.
settings-agents = الوكلاء

## 一般

settings-general = عام
# Under 「一般」 in the list of the settings: whether Ctrl+Enter sends.
settings-general-value-on = الإرسال عبر Ctrl+Enter: مفعّل
settings-general-value-off = الإرسال عبر Ctrl+Enter: معطّل
# What 「設定を探す」 finds 「一般」 by, never shown.
settings-general-words = الإرسال عبر Ctrl+Enter إرسال سطر جديد فاصل أسطر Return

settings-ctrl-enter-send = الإرسال عبر Ctrl+Enter
settings-ctrl-enter-send-description = عند التفعيل، يبدأ Enter سطرًا جديدًا في مربع الرسالة، ويكون الإرسال عبر Ctrl+Enter (أو { "\u2066⌘+Enter\u2069" } على macOS). وعند التعطيل، يكون الإرسال عبر Enter، ويبدأ Shift+Enter سطرًا جديدًا. هذا الإعداد لهذا الجهاز فقط.
settings-ctrl-enter-send-not-saved = تعذّر حفظ طريقة الإرسال. { $error }

## 表示

settings-display = العرض
# Under 「表示」 in the list of the settings.
settings-display-value = نص المحادثة { $size } بكسل
# What 「設定を探す」 finds 「表示」 by, never shown.
settings-display-words = نص المحادثة حجم النص الخط عيّنة استعادة الإعداد الافتراضي

settings-theme = السمة
settings-theme-description = ألوان الشاشة بأكملها. إلى أن تختار سمة، تُستخدم ألوان المكوّن الإضافي للسمات المفعّل لديك. هذا الإعداد لهذا الجهاز فقط.
# Gasho's own themes. The others go by their names, the same in every language.
settings-theme-gasho = { "\u200F" }Gasho (الافتراضية)
settings-theme-light = فاتحة
settings-theme-not-saved = تعذّر حفظ السمة. { $error }
# On the card of a theme plugin, on the plugins screen.
settings-theme-plugin-note = يمكنك اختيار السمة في الإعدادات، ضمن «العرض».
# What 「設定を探す」 finds 「表示」 by where it has 「テーマ」, besides the themes' names, never shown.
settings-theme-words = السمة سمة نظام الألوان ألوان

settings-island-header = عرض الترويسة على شكل Dynamic Island
settings-island-header-description = تطفو ترويسة شاشة الجلسة فوق المحادثة على شكل Dynamic Island. تكون مطوية عادةً، وتُفتح عند وضع المؤشر عليها. هذا الإعداد لهذا الجهاز فقط.
settings-island-header-not-saved = تعذّر حفظ إعداد الترويسة. { $error }

settings-text-size = حجم نص المحادثة
# In the bubble of the 「i」 beside the title, as the other cards' descriptions are; last, where the setting is kept.
settings-text-size-description = نص المحادثة في شاشة الجلسة. أما مربع الرسالة فلا يتغير. هذا الإعداد لهذا الجهاز فقط.
settings-text-size-description-plugins = نص المحادثة في شاشة الجلسة والنص الذي تقرؤه في شاشات الإضافات. لا يتغير مربع الرسالة ولا الأزرار. هذا الإعداد لهذا الجهاز فقط.
# Right after the size, such as 14px.
settings-text-size-standard = { " " }(افتراضي)
settings-text-size-reset = استعادة الإعداد الافتراضي
settings-text-size-smaller = تصغير
settings-text-size-larger = تكبير
settings-text-size-sample = عيّنة
settings-text-size-not-saved = تعذّر حفظ حجم النص. { $error }

# The conversation shown as the sample, in Markdown: what a person asks an agent, and its answer.
settings-sample-request = أحيانًا لا يمكن الضغط على زر تسجيل الدخول. ابحث عن السبب وأصلحه
settings-sample-cause = كان السبب هو الشرط الذي يعطّل الزر. فعند وجود **مسافات** قبل عنوان البريد الإلكتروني أو بعده، كان العنوان يُعدّ غير صالح.
settings-sample-trimmed = أصبحت المسافات قبل العنوان وبعده تُزال قبل التحقق
settings-sample-tested = أُضيف اختبار لـ `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

# What it is read out as.
settings-about = حول { $title }

## 通知

settings-notifications = الإشعارات
# Under 「通知」 in the list of the settings: how many kinds this device is notified of.
settings-notifications-on = { $count ->
    [one] مفعّلة · نوع واحد
    [two] مفعّلة · نوعان
    [few] مفعّلة · { $count } أنواع
    [many] مفعّلة · { $count } نوعًا
   *[other] مفعّلة · { $count } نوع
}
settings-notifications-off = معطّلة
# What 「設定を探す」 finds 「通知」 by, never shown.
settings-notifications-words = جرس إشعارات سطح المكتب الإشعارات على هذا الجهاز الإشعارات في الرئيسية تم بانتظارك جاهز للإدخال خطأ

settings-notify = الإشعارات على هذا الجهاز
settings-notify-description = أثناء عمل Gasho، تعرض إشعارات النظام اسم الجلسة ونوع الإشعار فقط، ولا تعرض محتوى المحادثة أبدًا. ولا تصل إشعارات إلى هذا الجهاز ما دام Gasho في المقدمة. هذا الإعداد لهذا الجهاز فقط.
settings-notify-choose = فعّل هذا الخيار لاختيار أنواع الإشعارات.
settings-notify-not-saved = تعذّر حفظ إعدادات الإشعارات. { $error }
# { $why }: what the OS says.
settings-notify-not-shown = تعذّر عرض إشعار على هذا الجهاز: { $why }

settings-home-notify = الإشعارات في الرئيسية
settings-home-notify-description = الأنواع التي تظهر في قائمة الإشعارات في الرئيسية، وفي العدد بجانب «الرئيسية»، وعلى أيقونات الجرس في الشريط الجانبي وعلامات التبويب. تبقى إشعارات الأنواع التي تعطّلها محفوظة. أما ما يصل إلى هذا الجهاز فيحدده «الإشعارات على هذا الجهاز». هذا الإعداد موحّد على كل الأجهزة.

# The kinds of notification, and when each comes (src/notify.rs).
settings-notify-done = تم
settings-notify-done-note = عندما ينهي الوكيل رده
settings-notify-permission = بانتظارك
settings-notify-permission-note = عندما يحتاج طلب إذن أو سؤال أو خطة إلى ردك
settings-notify-idle = جاهز للإدخال
settings-notify-idle-note = عندما لا يكون هناك إدخال لفترة بعد الرد
settings-notify-error = خطأ
settings-notify-error-note = عندما تتوقف جلسة بسبب خطأ

## The agents' defaults

# Under an agent in the list of the settings, where neither a model nor an Effort is set.
settings-agent-default = الإعداد الافتراضي في { $agent }
# There too, in place of the Effort: the model has no Effort levels.
settings-no-effort = بلا Effort
# What 「設定を探す」 finds Claude Code, Codex and Antigravity, and Qwen Code by, never shown.
settings-claude-words = الوكيل الافتراضي النموذج الافتراضي Effort الافتراضي Opus Fable Sonnet Haiku
settings-agent-words = الوكيل الافتراضي النموذج Effort
settings-qwen-words = الوكيل الافتراضي النموذج Effort بلا تفكير
# Of 「既定」, which has all of the agents' in one category.
settings-defaults-words = الوكيل الافتراضي النموذج Effort الأسعار

settings-default-agent = تعيينه وكيلًا افتراضيًا
# 「＋」 is the button that starts a session.
settings-default-agent-claude = يبدأ الزر «+» جلسة Claude Code. ويتعطّل هذا الخيار عند تعيين وكيل آخر افتراضيًا. هذا الإعداد موحّد على كل الأجهزة.
settings-default-agent-other = يبدأ الزر «+» جلسة { $agent }، أو جلسة Claude Code على خادم عمل لا يمكنه استخدام { $agent }. عطّل هذا الخيار للعودة إلى Claude Code. هذا الإعداد موحّد على كل الأجهزة.
# Of the settings in a window of their own, where the agents' defaults are in one category.
settings-defaults-agent = الوكيل الافتراضي
settings-defaults-agent-description = الوكيل الذي يبدأه الزر «+». إذا لم يكن الوكيل الذي تختاره متاحًا على خادم عمل، تبدأ هناك جلسة Claude Code. هذا الإعداد موحّد على كل الأجهزة.
settings-defaults-claude-description = النموذج ومستوى Effort لجلسات Claude Code الجديدة، سواء بدأت من الشاشة أو من مكوّن إضافي أو عبر gasho-daemon session launch. إذا لم يكن المستوى متوفرًا في النموذج، تبدأ الجلسة بأقرب مستوى متوفر فيه. بعد بدء الجلسة، يمكنك تبديلهما من مربع الرسالة. لا يُستخدم هذا الإعداد عند إعادة فتح جلسة أو تفريعها. وهو موحّد على كل الأجهزة.
settings-defaults-pick-model = اختيار نموذج
settings-defaults-models = نماذج { $agent }
settings-defaults-price = الإدخال { "\u2066" }${ $input }{ "\u2069" } · الإخراج { "\u2066" }${ $output }{ "\u2069" }
settings-defaults-model-missing = النموذج { $model } { $why }.

settings-claude-model-description = نموذج جلسات Claude Code الجديدة، سواء بدأت من الشاشة أو من مكوّن إضافي أو عبر gasho-daemon session launch. بعد بدء الجلسة، يمكنك تبديل نموذجها من مربع الرسالة. لا يُستخدم هذا الإعداد عند إعادة فتح جلسة أو تفريعها. وهو موحّد على كل الأجهزة.
settings-claude-effort-description = مستوى Effort لجلسات Claude Code الجديدة. إذا لم يكن المستوى متوفرًا في النموذج، تبدأ الجلسة بأقرب مستوى متوفر فيه. لا يُستخدم هذا الإعداد عند إعادة فتح جلسة أو تفريعها. وهو موحّد على كل الأجهزة.
# Of an agent whose gasho-daemon leaves out an Effort the model does not have (Codex).
settings-agent-model-description = النموذج ومستوى Effort لجلسات { $agent } الجديدة، سواء بدأت من الشاشة أو من مكوّن إضافي أو عبر gasho-daemon session launch. إذا لم يتوفر أحدهما في { $agent } على خادم العمل، تبدأ الجلسة من دونه ويظهر ذلك على الشاشة. لا يُستخدم هذا الإعداد عند إعادة فتح جلسة أو تفريعها. وهو موحّد على كل الأجهزة.
# Of one whose gasho-daemon takes a near one instead (Antigravity, Qwen Code).
settings-agent-model-description-near = النموذج ومستوى Effort لجلسات { $agent } الجديدة، سواء بدأت من الشاشة أو من مكوّن إضافي أو عبر gasho-daemon session launch. إذا لم يتوفر النموذج في { $agent } على خادم العمل، تبدأ الجلسة من دونه. وإذا لم يتوفر مستوى Effort في النموذج، يُستخدم أقرب مستوى إليه. وفي الحالتين يظهر ذلك على الشاشة. لا يُستخدم هذا الإعداد عند إعادة فتح جلسة أو تفريعها. وهو موحّد على كل الأجهزة.

# Under 「既定」 among the models: what the agent itself is set to is used.
settings-model-own = حسب إعداد { $agent } على خادم العمل
# Under a model set as the default that is not in the list.
settings-model-not-listed = غير موجود في القائمة
settings-model-not-anywhere = غير موجود في قائمة أي خادم عمل
settings-model-not-on-pro = غير متاح في خطة Pro
# The last of the models: opens and closes the rest of them.
settings-more-models = نماذج أخرى
settings-no-fable-on-pro = لا يمكن استخدام Fable على خادم عمل يستخدم خطة Pro. وحتى إن كان Fable هو النموذج الافتراضي، تبدأ الجلسات هناك بالنموذج الافتراضي في Claude Code.
settings-no-models-yet = افتح جلسة { $agent }، وسيمكنك الاختيار من نماذج { $agent } هنا.

# Under the Effort levels, where 「既定」 is picked.
settings-claude-effort-own = تبدأ الجلسة حسب إعداد Claude Code على خادم العمل (effortLevel).
settings-agent-effort-own = تبدأ الجلسة حسب إعداد { $agent }.
settings-model-without-effort = لا توجد مستويات Effort في { $model }.
# The Effort levels that are not Claude Code's, and what each does. 「思考なし」 is one's name.
settings-effort-none = بلا تفكير
settings-effort-none-note = يجيب دون تفكير
settings-effort-minimal-note = يجيب بأقل قدر من التفكير
settings-effort-ultra-note = يفكر أطول وقت ويقسّم العمل تلقائيًا

# Why what is set will not be used as it is.
settings-default-model-gone = النموذج الافتراضي «{ $model }» غير موجود في قائمة { $agent } على أي خادم عمل. ستبدأ الجلسات بالنموذج الافتراضي في { $agent } بدلًا منه.
settings-default-effort-without = لا توجد مستويات Effort في { $model }. ستبدأ الجلسات دون مستوى Effort الافتراضي «{ $effort }».
settings-default-effort-near = مستوى Effort الافتراضي «{ $effort }» غير متوفر في { $model }. ستبدأ الجلسات بأقرب مستوى متوفر فيه.
settings-default-effort-not-on-model = لا يمكن استخدام مستوى Effort الافتراضي «{ $effort }» مع { $model }. ستبدأ الجلسات بمستوى Effort الافتراضي في { $agent } بدلًا منه.
settings-default-effort-not-on-any = لا يمكن استخدام مستوى Effort الافتراضي «{ $effort }» مع أي من نماذج { $agent }. ستبدأ الجلسات بمستوى Effort الافتراضي في { $agent } بدلًا منه.

## サイドバー

settings-sidebar = الشريط الجانبي
# Under 「サイドバー」 in the list of the settings: the headings for the worktrees, or the items of the sidebar and those
# hidden from it.
settings-sidebar-value-no-headings = لا توجد عناوين worktrees
settings-sidebar-value-headings = { $count ->
    [one] عنوان واحد للـ worktrees
    [two] عنوانان للـ worktrees
    [few] { $count } عناوين للـ worktrees
    [many] { $count } عنوانًا للـ worktrees
   *[other] { $count } عنوان للـ worktrees
}
settings-sidebar-value-items = { $count ->
    [one] عنصر واحد · المخفي: { $hidden }
    [two] عنصران · المخفي: { $hidden }
    [few] { $count } عناصر · المخفي: { $hidden }
    [many] { $count } عنصرًا · المخفي: { $hidden }
   *[other] { $count } عنصر · المخفي: { $hidden }
}
# What 「設定を探す」 finds 「サイドバー」 by, never shown.
settings-sidebar-words = عناوين الـ worktrees حالاتك الخاصة عناصر الشريط الجانبي إعادة الترتيب أدوات أخرى استعادة الترتيب الأصلي

# How the items show: with their names, or as tiles with their icon alone.
settings-item-look = طريقة عرض عناصر الشريط الجانبي
settings-item-look-description = كيفية ظهور العناصر في أعلى الشريط الجانبي، من «الرئيسية» إلى «الإعدادات». هذا الإعداد لهذا الجهاز فقط.
settings-item-look-names = مع الأسماء
# Beside 名前も出す.
settings-item-look-standard = { " " }(افتراضي)
settings-item-look-tiles = الأيقونات فقط
settings-item-look-not-saved = تعذّر حفظ طريقة عرض عناصر الشريط الجانبي. { $error }
# What 「設定を探す」 finds 「サイドバー」 by too, never shown.
settings-item-look-words = طريقة عرض عناصر الشريط الجانبي مع الأسماء الأيقونات فقط مربعات

settings-items = عناصر الشريط الجانبي
settings-items-description = اسحب أو استخدم ↑↓ لإعادة الترتيب. عطّل عنصرًا أضافه مكوّن إضافي لإخفائه من الشريط الجانبي، ويبقى بإمكانك فتحه من «أدوات أخرى» فوق «الإعدادات». هذا الإعداد موحّد على كل الأجهزة.
settings-items-reset = استعادة الترتيب الأصلي
settings-items-drag = اسحب لإعادة الترتيب
# { $item }: the item's name.
settings-items-show = إظهار { $item } في الشريط الجانبي
# Under an item's name: whose it is, Gasho's or a plugin's, and whether it is hidden.
settings-items-of-gasho = من عناصر Gasho
settings-items-of-plugin = المكوّن الإضافي { $plugin }
settings-items-of-plugin-hidden = المكوّن الإضافي { $plugin } · في «أدوات أخرى»
# The rows that stay last, 「その他のツール」 with the hidden items in it and 「設定」, and what is under their names.
settings-items-more = أدوات أخرى
settings-items-more-holds = { $count ->
    [one] تضم عنصرًا مخفيًا واحدًا. مكانها دائمًا فوق «الإعدادات»
    [two] تضم عنصرين مخفيين. مكانها دائمًا فوق «الإعدادات»
    [few] تضم { $count } عناصر مخفية. مكانها دائمًا فوق «الإعدادات»
    [many] تضم { $count } عنصرًا مخفيًا. مكانها دائمًا فوق «الإعدادات»
   *[other] تضم { $count } عنصر مخفي. مكانها دائمًا فوق «الإعدادات»
}
settings-items-more-empty = تظهر فقط عند وجود عناصر مخفية
settings-items-last = في الأخير دائمًا

settings-headings = عناوين الـ worktrees
# 「手で決めた状態」 is one of the ways to group the worktrees, in the menu of their list in the sidebar, and 「その他」
# the last heading, of the worktrees put under none.
settings-headings-description = العناوين المستخدمة عند تجميع الـ worktrees في الشريط الجانبي حسب «حالاتك الخاصة». لرؤيتها بهذا الترتيب، افتح القائمة ▤ في قائمة الـ worktrees بالشريط الجانبي، واختر التجميع حسب «حالاتك الخاصة». اسحب أي worktree إلى عنوان لوضعه تحته. أما الـ worktrees التي لم تضعها تحت عنوان، والتي حُذف عنوانها، فتظهر في النهاية تحت «أخرى». والعناوين وما تحتها من worktrees هي نفسها على كل الأجهزة.
settings-headings-count = { $count ->
    [one] عنوان واحد
    [two] عنوانان
    [few] { $count } عناوين
    [many] { $count } عنوانًا
   *[other] { $count } عنوان
}
settings-headings-none = لا توجد عناوين بعد. تظهر كل الـ worktrees تحت «أخرى».
settings-headings-add = إضافة عنوان
settings-headings-delete = حذف
settings-headings-too-long = الحد الأقصى لطول اسم العنوان { $max } حرفًا.
# Tooltips of the arrows that move a heading, or an item of the sidebar.
settings-move-up = نقل إلى الأعلى
settings-move-down = نقل إلى الأسفل

## プラグイン

settings-plugins = المكوّنات الإضافية
# What 「設定を探す」 finds 「プラグイン」 by, besides the plugins' names and their settings', never shown.
settings-plugins-words = إعدادات المكوّنات الإضافية
# Of 「オーケストレーション」.
settings-orchestration-words = المنسّق الأدوار النماذج المرشّحون Effort إضافة دور استخدام قليل الحدود نقاط قوة النماذج استعادة الإعدادات الافتراضية

## バージョン

settings-versions = الإصدارات
# What 「設定を探す」 finds 「バージョン」 by, never shown.
settings-versions-words = الإصدارات إصدار gasho-hub gasho-daemon gasho-gpui واجهة API للمكوّنات الإضافية نسخ تحديث
settings-versions-hub = خادم Gasho (gasho-hub)
settings-versions-build = بناء التطبيق
settings-versions-plugin-api = واجهة API للمكوّنات الإضافية
# { $name }: a working server.
settings-versions-daemon = gasho-daemon ({ $name })
# Beside a working server's version.
settings-versions-plugin-api-of = واجهة API للمكوّنات الإضافية { $version }
# A line of what is copied: { $version } is such as gasho-hub: 1.82.0, and { $details } what is said beside it.
settings-versions-line = { "\u200F" }{ $version } ({ $details })
settings-versions-copy = نسخ الإصدارات
settings-versions-copied = تم النسخ
# Beside a version: a newer one, which can be updated to from Gasho, or not.
settings-versions-update = يمكن التحديث إلى { $version }
settings-versions-newer = صدر { $version }
# Their tooltip.
settings-versions-open-updates = فتح التحديثات في شاشة الأجهزة

## ログ

settings-logs = السجلات
settings-logs-words = سجل تشغيل أخطاء تحذيرات تصدير
settings-logs-source = السجل المعروض
settings-logs-level = المستوى
settings-logs-level-all = كل المستويات
settings-logs-level-info = المعلومات فما فوق
settings-logs-level-warn = التحذيرات فما فوق
settings-logs-level-error = الأخطاء فقط
settings-logs-since = اليوم الأول
settings-logs-since-all = من البداية
settings-logs-since-day = من: { $day }
settings-logs-until = اليوم الأخير
settings-logs-until-all = حتى الأحدث
settings-logs-until-day = حتى: { $day }
settings-logs-search = تصفية بالكلمات
settings-logs-refresh = إعادة التحميل
settings-logs-export = تصدير
settings-logs-offline = تتعذر قراءة السجل لعدم وجود اتصال.
settings-logs-outdated = لقراءة السجل يلزم تحديث: { $programs }
settings-logs-off = حفظ السجل معطّل في الإعدادات.
settings-logs-unreadable = تعذّرت قراءة السجل.
settings-logs-no-answer = لم يصل أي رد.
settings-logs-none = لا توجد أسطر مطابقة.
settings-logs-empty = لا توجد سجلات بعد.
settings-logs-end = لا توجد سجلات أقدم.
settings-logs-searched = لا توجد أسطر مطابقة حتى هنا.
settings-logs-search-on = متابعة البحث
settings-logs-skipped = أسطر تعذّرت قراءتها: { $count }
settings-logs-saved = تم الحفظ: { $file }
settings-logs-not-saved = تعذّر الحفظ: { $error }

## モニタ

settings-monitor = المراقبة
settings-monitor-words = المراقبة العتاد المعالج الذاكرة القرص الشبكة الحمل الاستخدام CPU GPU
settings-monitor-every = تحديث كل ثانيتين
settings-monitor-outdated = حدّث gasho-daemon وخادم Gasho لتظهر القيم هنا.
settings-monitor-outdated-direct = حدّث gasho-daemon لتظهر القيم هنا.
settings-monitor-behind = التحديث متوقف ما دامت النافذة خلف نافذة أخرى.
settings-monitor-stopped = توقف التحديث.
settings-monitor-cores = { $count ->
    [one] نواة واحدة
    [two] نواتان
    [few] { $count } أنوية
    [many] { $count } نواة
   *[other] { $count } نواة
}
settings-monitor-load = الحمل { $load }
settings-monitor-disk = القرص
settings-monitor-network = الشبكة
settings-monitor-read = القراءة { $speed }
settings-monitor-written = الكتابة { $speed }
settings-monitor-received = الوارد { $speed }
settings-monitor-sent = الصادر { $speed }
settings-monitor-speed = { $amount }/ث
settings-monitor-highest = الأقصى { $speed }
settings-monitor-graph = آخر 5 دقائق: { $values }
settings-monitor-range = من { $low } إلى { $high }
settings-monitor-gpus-unreadable = تتعذر قراءة قيم GPU
settings-monitor-no-gpu = لا يوجد GPU
settings-monitor-gpu-driver = تتعذر قراءة نسبة الاستخدام لأن nvidia-smi غير متاح
settings-monitor-gpu-permission = تتعذر قراءة نسبة الاستخدام دون صلاحية
settings-monitor-gpu-unsupported = تتعذر قراءة نسبة استخدام GPU هذا
settings-monitor-unreadable = تتعذر القراءة
settings-monitor-disk-space-unreadable = تتعذر قراءة المساحة المستخدمة
settings-monitor-disk-speed-unreadable = تتعذر قراءة سرعة القراءة والكتابة

## Errors

settings-file-missing = لم يُعثر على ملف الإعدادات.
# A change of the headings. { $error } is one of the two below, or why the Gasho server refused.
settings-not-saved = تعذّر الحفظ: { $error }
settings-refused = رفض خادم Gasho ذلك.
settings-no-answer = لم يصل أي رد.
