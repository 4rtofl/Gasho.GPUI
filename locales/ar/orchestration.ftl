# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = تنسيق الوكلاء

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = تصبح هذه الجلسة المنسّق: تُسند العمل إلى جلسات وكلاء ونماذج أخرى، ثم تجمع نتائجها.
orchestration-commander-model = نموذج المنسّق
# In the menu of a 「＋」, beside the item that starts a session.
orchestration-launch = البدء مع تنسيق الوكلاء…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

# { $limit }: usage-week-limit and the others like it, or orchestration-limit-of-model.
orchestration-limit = { $limit } في { $agent }
orchestration-limit-of-account = { $limit } في { $agent } ({ $account })
# Of one model, or a group of them, alone.
orchestration-limit-of-model = حد { $model }
# { $limit }: one of the two above. What happened, first in the card.
orchestration-reached = تم بلوغ { $limit }.
orchestration-used = استُخدم { "\u2066" }{ $percent }%{ "\u2069" } من { $limit }.
orchestration-near = اقترب بلوغ { $limit }.
# The same, as why the work went to another model.
orchestration-as-reached = بسبب بلوغ { $limit }
orchestration-as-used = بسبب استخدام { "\u2066" }{ $percent }%{ "\u2069" } من { $limit }
orchestration-as-near = بسبب اقتراب بلوغ { $limit }
# Right after what happened. { $reset }: usage-reset-at or usage-reset-on.
orchestration-resets = { " " }والحد { $reset }.
orchestration-reset-done = { " " }وقد تجدّد بالفعل.
# What comes of the session that is not handed over: alone, or in orchestration-not-switched.
orchestration-stays-once-usable = يمكنك المتابعة في هذه المحادثة عندما يصبح الاستخدام متاحًا من جديد
orchestration-stays-after-reset = يمكنك المتابعة في هذه المحادثة بعد تجدّد الحد
orchestration-stays = يمكنك المتابعة في هذه المحادثة كما هي
# 「切り替えない」 is the button beside it, orchestration-handoff-keep.
orchestration-not-switched = عند اختيار «عدم التبديل»: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = تسليم دور المنسّق
# 「引き継いで続行」 is its button, orchestration-handoff-go.
orchestration-handoff-about = باختيار «تسليم ومتابعة»، يصبح النموذج الذي تختاره المنسّق الجديد، فيتسلّم تقدّم الخطوات والعمل الجاري ويواصل. وتبقى هذه المحادثة.
orchestration-handoff-none = لا يوجد الآن نموذج يمكنه تسلّم العمل: كل النماذج غير متاحة أو لم يتبقَّ لها إلا استخدام قليل. وتبقى هذه المحادثة.
# Beside the first of the models.
orchestration-handoff-best = موصى به
orchestration-handoff-keep = عدم التبديل
orchestration-handoff-go = تسليم ومتابعة
orchestration-handoff-going = جارٍ التسليم…
orchestration-handoff-failed = لم ينجح ذلك. حاول مرة أخرى.
# At the top of the screen, once the session was left. { $says }: what the Gasho server or gasho-daemon says.
orchestration-handoff-notice = تسليم «{ $session }»: { $says }
# Under the header of a session whose work went on with another model.
orchestration-rerouted = تم التبديل من { $from } إلى { $to }
orchestration-trust = الوثوق بالمجلد
orchestration-trust-asks = هل تريد الوثوق بهذا المجلد وبدء «{ $name }»؟
orchestration-trust-about = إذا وثقت به، فسيتمكن Claude Code من قراءة ملفات هذا المجلد والكتابة فيها ومن تشغيل الأوامر. وقد تعمل الإعدادات والـ hooks الموجودة في المجلد دون أن تُسأل. يحفظ Claude Code اختيارك، ولن تُسأل مرة أخرى.
orchestration-trust-changed = تغيّرت تنبيهات Claude Code، لذلك لم يتم الوثوق بالمجلد بعد. راجع التنبيهات الجديدة ثم أجب مرة أخرى.
orchestration-trust-refusing = عند اختيار «عدم الوثوق»: لن تبدأ هذه المهمة، وسيُبلَّغ المنسّق بذلك
orchestration-trust-refuse = عدم الوثوق
orchestration-trust-go = الوثوق والبدء
orchestration-trust-going = جارٍ البدء…
orchestration-trust-notice = الوثوق بمجلد «{ $name }»: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } غير مثبّت
orchestration-logged-out = لم يُسجَّل الدخول إلى { $agent }
orchestration-untold = تعذّر التحقق من حالة { $agent }
orchestration-no-account = اتصال API هذا غير موجود

## 設定 (src/ui/settings/orchestration.rs)

# Under 「オーケストレーション」 in the list of the settings. { $changed }: one of the two after it.
orchestration-value = { $count ->
    [one] دور واحد · { $changed }
    [two] دوران · { $changed }
    [few] { $count } أدوار · { $changed }
    [many] { $count } دورًا · { $changed }
   *[other] { $count } دور · { $changed }
}
orchestration-value-built-in = دون تغيير
orchestration-value-changed = مع تغييرات
orchestration-needs-update = يلزم التحديث
orchestration-old-hub = يتطلّب ذلك إصدارًا من خادم Gasho (gasho-hub) يمكنه حفظ هذه الإعدادات. حدّث gasho-hub لتغييرها هنا.
orchestration-old-daemon = لا يوجد خادم عمل يدعم إصدار gasho-daemon عليه هذه الإعدادات. حدّث gasho-daemon لتغييرها هنا.
orchestration-not-saved-yet = ما يظهر هنا لم يُحفظ بعد. ما زالت أجهزتك الأخرى وgasho-daemon تستخدم الإعدادات السابقة.
orchestration-not-kept = تعذّر الحفظ: { $why }
orchestration-discard = تجاهل التغييرات
orchestration-save-again = إعادة محاولة الحفظ
orchestration-reset = استعادة الإعدادات الافتراضية
orchestration-reset-ask = هل تريد مسح كل إعدادات تنسيق الوكلاء والعودة إلى الإعدادات المدمجة؟ سيُمسح أيضًا ما أضفته من أدوار وما عدّلته من نقاط القوة.
orchestration-reset-confirm = العودة إلى الإعدادات المدمجة

## Its orchestrator

orchestration-commander = المنسّق
orchestration-commander-about = النموذج المحدد أولًا عند تفعيل «تنسيق الوكلاء» في شاشة بدء الجلسة
orchestration-commander-none = غير محدد (يُختار في شاشة بدء الجلسة)
orchestration-own-model = النموذج الافتراضي
# A model with its agent, as a list of those of every agent has it.
orchestration-model-of = { "\u200F" }{ $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (اتصال API)
# Whose model it is, beside its name.
orchestration-api-of = اتصال API لـ { $agent }

## Its roles

orchestration-roles = النماذج حسب الدور
orchestration-roles-about = أدوار العمل الذي يُسنده المنسّق. يتولّى الدورَ أول نموذج متاح من المرشّحين، بدءًا من الأعلى. هذا الإعداد موحّد على كل الأجهزة.
orchestration-role = الدور
orchestration-role-model = النموذج
# Over the roles where the two are in one column.
orchestration-role-and-model = الدور والنموذج
# Beside a role: one that is the person's own, or one built in that was changed.
orchestration-role-own = مخصّص
orchestration-role-changed = معدّل
orchestration-role-no-model = لا يوجد نموذج متاح الآن
# Beside the model that takes a role: how many more candidates it has.
orchestration-role-others = { $count ->
    [one] وواحد آخر
    [two] واثنان آخران
    [few] و{ $count } أخرى
    [many] و{ $count } أخرى
   *[other] و{ $count } أخرى
}
# Why a model was passed over. { $why }: one of the texts of 「Why a model cannot be used」.
orchestration-passed = { "\u200F" }{ $model }: { $why }
orchestration-unread = يقرأ gasho-daemon قائمة نماذج { $agent } عند إسناد أول عمل إليه
orchestration-unread-short = لم يُعرف بعد هل يمكن استخدامه
orchestration-role-reset = استعادة الإعداد المدمج لهذا الدور
orchestration-role-delete = حذف هذا الدور
orchestration-candidate-add = إضافة نموذج…
orchestration-candidate-remove = إزالة من المرشّحين
orchestration-role-new = إضافة دور
orchestration-role-new-name = اسم الدور (مثال: الترجمة)
orchestration-role-new-model = النموذج…
orchestration-role-new-add = إضافة
orchestration-role-no-name = أدخل اسمًا للدور.
orchestration-role-there = «{ $name }» موجود بالفعل.
orchestration-role-pick-model = اختر نموذجًا للدور.
orchestration-role-too-many = الحد الأقصى للأدوار المعدّلة والمضافة معًا هو { $max }.

## The Effort of a role

orchestration-effort-recommended = موصى به
# { $levels }: an Effort level, or orchestration-effort-range.
orchestration-effort-recommended-of = موصى به ({ $levels })
# { $usual }, { $hard }: the levels for usual work and for hard work.
orchestration-effort-range = { "\u200F" }{ $usual }–{ $hard }
# Beside an Effort level that was set.
orchestration-effort-fixed = ثابت
orchestration-effort-as-role = مثل الدور
orchestration-effort-fixed-about = يعمل بهذا المستوى مهما قرّر المنسّق، أو بمستوى قريب منه إن لم يكن متوفرًا في النموذج.
orchestration-effort-about = يحدّده المنسّق حسب صعوبة العمل.
orchestration-effort-usual-about = عادةً { $usual }. وقد يغيّره المنسّق بما يناسب العمل.
orchestration-effort-range-about = عادةً { $usual }، و{ $hard } للعمل الصعب. وقد يغيّره المنسّق.

## What the models are good at

orchestration-models = نقاط قوة النماذج
orchestration-models-about = يقرؤها المنسّق عند اختيار نموذج للعمل. وهي موحّدة على كل الأجهزة.
orchestration-models-others = نماذج أخرى ({ $count })
orchestration-models-none = لم يُكتب شيء بعد
orchestration-tags = نقاط القوة (افصل بينها بفواصل)
orchestration-tags-example = مثال: السرعة، البحث
orchestration-tags-too-many = الحد الأقصى لعدد نقاط القوة هو { $max }.
orchestration-tag-too-long = الحد الأقصى لطول كل نقطة قوة { $max } حرفًا.
orchestration-note = ملاحظات
orchestration-note-example = مثال: جيد في مراجعة Rust
orchestration-model-reset = العودة إلى الإعداد المدمج
orchestration-model-clear = مسح

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = عندما يتبقى استخدام قليل
orchestration-limits-about = النسبة التي يمكن استخدامها من الحد قبل انتقال العمل إلى نموذج آخر، حتى لا يتوقف. تنتقل المهام المُسنَدة تلقائيًا، أما المنسّق فيسألك أولًا. هذا الإعداد موحّد على كل الأجهزة.
orchestration-limits-worker = المهام المُسنَدة
orchestration-limits-worker-about = عند بلوغ هذه النسبة، تنتقل المهمة تلقائيًا إلى المرشّح التالي للدور
orchestration-limits-commander-about = عند بلوغ هذه النسبة، يظهر سؤال في المحادثة عن التسليم إلى نموذج آخر
orchestration-limits-default = { "\u2066" }{ $share }%{ "\u2069" } (الافتراضي)
