# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = תזמור סוכנים

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = הסשן הזה הופך למתזמר: הוא מאציל עבודה לסשנים של סוכנים ומודלים אחרים, ומאחד את התוצאות שלהם.
orchestration-commander-model = המודל של המתזמר
# In the menu of a 「＋」, beside the item that starts a session.
orchestration-launch = התחלה עם תזמור סוכנים…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

# { $limit }: usage-week-limit and the others like it, or orchestration-limit-of-model.
orchestration-limit = { $limit } ב-{ $agent }
orchestration-limit-of-account = { $limit } ב-{ $agent } ({ $account })
# Of one model, or a group of them, alone.
orchestration-limit-of-model = מגבלה ל-{ $model }
# { $limit }: one of the two above. What happened, first in the card.
orchestration-reached = { $limit } נוצלה במלואה.
orchestration-used = { $limit } נוצלה ב-{ "\u2066" }{ $percent }%{ "\u2069" }.
orchestration-near = { $limit } כמעט נוצלה במלואה.
# The same, as why the work went to another model.
orchestration-as-reached = כי { $limit } נוצלה במלואה
orchestration-as-used = כי { $limit } נוצלה ב-{ "\u2066" }{ $percent }%{ "\u2069" }
orchestration-as-near = כי { $limit } כמעט נוצלה במלואה
# Right after what happened. { $reset }: usage-reset-at or usage-reset-on.
orchestration-resets = { " " }השימוש { $reset }.
orchestration-reset-done = { " " }השימוש כבר התאפס.
# What comes of the session that is not handed over: alone, or in orchestration-not-switched.
orchestration-stays-once-usable = אפשר יהיה להמשיך בשיחה הזאת כשהשימוש יתאפשר שוב
orchestration-stays-after-reset = אפשר יהיה להמשיך בשיחה הזאת אחרי האיפוס
orchestration-stays = אפשר להמשיך בשיחה הזאת כפי שהיא
# 「切り替えない」 is the button beside it, orchestration-handoff-keep.
orchestration-not-switched = בבחירה "ללא החלפה": { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = העברת תפקיד המתזמר
# 「引き継いで続行」 is its button, orchestration-handoff-go.
orchestration-handoff-about = בלחיצה על "העברה והמשך", המודל שנבחר הופך למתזמר החדש. הוא מקבל את ההתקדמות בשלבים ואת העבודה שבתהליך, וממשיך. השיחה הזאת נשארת.
orchestration-handoff-none = אין כרגע מודל שיכול לקבל את העבודה: כל המודלים לא זמינים, או שנשאר להם מעט שימוש. השיחה הזאת נשארת.
# Beside the first of the models.
orchestration-handoff-best = מומלץ
orchestration-handoff-keep = ללא החלפה
orchestration-handoff-go = העברה והמשך
orchestration-handoff-going = מעביר…
orchestration-handoff-failed = הפעולה נכשלה. יש לנסות שוב.
# At the top of the screen, once the session was left. { $says }: what the Gasho server or gasho-daemon says.
orchestration-handoff-notice = העברת "{ $session }": { $says }
# Under the header of a session whose work went on with another model.
orchestration-rerouted = בוצע מעבר מ-{ $from } ל-{ $to }
orchestration-trust = מתן אמון בתיקייה
orchestration-trust-asks = לתת אמון בתיקייה הזאת ולהתחיל את "{ $name }"?
orchestration-trust-about = אחרי מתן האמון, Claude Code יוכל לקרוא את הקבצים בתיקייה הזאת, לכתוב בהם ולהריץ פקודות. ההגדרות וה-hooks שבתיקייה עשויים לפעול בלי לבקש אישור. Claude Code זוכר את הבחירה, והשאלה לא תופיע שוב.
orchestration-trust-changed = האזהרות מ-Claude Code השתנו, ולכן עדיין לא ניתן אמון בתיקייה. יש לבדוק את האזהרות החדשות ולענות שוב.
orchestration-trust-refusing = בבחירה "ללא מתן אמון": המשימה לא תתחיל, והמתזמר יקבל על כך הודעה
orchestration-trust-refuse = ללא מתן אמון
orchestration-trust-go = מתן אמון והתחלה
orchestration-trust-going = מתחיל…
orchestration-trust-notice = מתן אמון בתיקייה של "{ $name }": { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } לא מותקן
orchestration-logged-out = נדרשת התחברות ל-{ $agent }
orchestration-untold = לא ניתן היה לבדוק את המצב של { $agent }
orchestration-no-account = חיבור ה-API הזה לא קיים

## 設定 (src/ui/settings/orchestration.rs)

# Under 「オーケストレーション」 in the list of the settings. { $changed }: one of the two after it.
orchestration-value = { $count ->
    [one] תפקיד אחד · { $changed }
    [two] 2 תפקידים · { $changed }
   *[other] { $count } תפקידים · { $changed }
}
orchestration-value-built-in = ללא שינוי
orchestration-value-changed = עם שינויים
orchestration-needs-update = נדרש עדכון
orchestration-old-hub = נדרשת גרסה של שרת Gasho (gasho-hub) שיכולה לשמור את ההגדרות האלה. כדי לשנות אותן כאן, יש לעדכן את gasho-hub.
orchestration-old-daemon = אין שרת עבודה עם גרסה של gasho-daemon שתומכת בהגדרות האלה. כדי לשנות אותן כאן, יש לעדכן את gasho-daemon.
orchestration-not-saved-yet = מה שמוצג כאן עדיין לא נשמר. המכשירים האחרים ו-gasho-daemon עדיין משתמשים בהגדרות הקודמות.
orchestration-not-kept = השמירה נכשלה: { $why }
orchestration-discard = ויתור על השינויים
orchestration-save-again = ניסיון שמירה נוסף
orchestration-reset = איפוס לברירת המחדל
orchestration-reset-ask = למחוק את כל הגדרות תזמור הסוכנים ולחזור להגדרות המובנות? גם התפקידים שנוספו והחוזקות שנערכו יימחקו.
orchestration-reset-confirm = חזרה להגדרות המובנות

## Its orchestrator

orchestration-commander = המתזמר
orchestration-commander-about = המודל שנבחר תחילה כשמפעילים את "תזמור סוכנים" במסך התחלת הסשן
orchestration-commander-none = לא נקבע (בוחרים במסך התחלת הסשן)
orchestration-own-model = מודל ברירת המחדל
# A model with its agent, as a list of those of every agent has it.
orchestration-model-of = { "\u200F" }{ $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (חיבור API)
# Whose model it is, beside its name.
orchestration-api-of = חיבור API ל-{ $agent }

## Its roles

orchestration-roles = מודלים לפי תפקיד
orchestration-roles-about = התפקידים בעבודה שהמתזמר מאציל. את התפקיד מקבל המועמד הזמין הראשון ברשימה, מלמעלה למטה. ההגדרה זהה בכל המכשירים.
orchestration-role = תפקיד
orchestration-role-model = מודל
# Over the roles where the two are in one column.
orchestration-role-and-model = תפקיד ומודל
# Beside a role: one that is the person's own, or one built in that was changed.
orchestration-role-own = מותאם אישית
orchestration-role-changed = שונה
orchestration-role-no-model = אין כרגע מודל זמין
# Beside the model that takes a role: how many more candidates it has.
orchestration-role-others = { $count ->
    [one] ועוד אחד
    [two] ועוד 2
   *[other] ועוד { $count }
}
# Why a model was passed over. { $why }: one of the texts of 「Why a model cannot be used」.
orchestration-passed = { "\u200F" }{ $model }: { $why }
orchestration-unread = { "\u200F" }gasho-daemon קורא את רשימת המודלים של { $agent } כשהוא מאציל לו עבודה לראשונה
orchestration-unread-short = עדיין לא ידוע אם אפשר להשתמש בו
orchestration-role-reset = איפוס התפקיד הזה
orchestration-role-delete = מחיקת התפקיד הזה
orchestration-candidate-add = הוספת מודל…
orchestration-candidate-remove = הסרה מהמועמדים
orchestration-role-new = הוספת תפקיד
orchestration-role-new-name = שם התפקיד (לדוגמה: תרגום)
orchestration-role-new-model = מודל…
orchestration-role-new-add = הוספה
orchestration-role-no-name = יש להזין שם לתפקיד.
orchestration-role-there = "{ $name }" כבר קיים.
orchestration-role-pick-model = יש לבחור מודל לתפקיד.
orchestration-role-too-many = אפשר לשנות ולהוסיף יחד עד { $max } תפקידים.

## The Effort of a role

orchestration-effort-recommended = מומלץ
# { $levels }: an Effort level, or orchestration-effort-range.
orchestration-effort-recommended-of = מומלץ ({ $levels })
# { $usual }, { $hard }: the levels for usual work and for hard work.
orchestration-effort-range = { "\u200F" }{ $usual }–{ $hard }
# Beside an Effort level that was set.
orchestration-effort-fixed = קבוע
orchestration-effort-as-role = כמו בתפקיד
orchestration-effort-fixed-about = פועל ברמה הזאת בלי קשר להחלטת המתזמר, או ברמה קרובה אם היא לא קיימת במודל.
orchestration-effort-about = המתזמר קובע לפי הקושי של העבודה.
orchestration-effort-usual-about = בדרך כלל { $usual }. המתזמר עשוי לשנות זאת בהתאם לעבודה.
orchestration-effort-range-about = בדרך כלל { $usual }, ו-{ $hard } לעבודה קשה. המתזמר עשוי לשנות זאת.

## What the models are good at

orchestration-models = החוזקות של המודלים
orchestration-models-about = המתזמר קורא אותן כשהוא בוחר מודל לעבודה. ההגדרה זהה בכל המכשירים.
orchestration-models-others = מודלים אחרים ({ $count })
orchestration-models-none = עדיין לא נכתב כלום
orchestration-tags = חוזקות (מופרדות בפסיקים)
orchestration-tags-example = לדוגמה: מהירות, מחקר
orchestration-tags-too-many = אפשר להזין עד { $max } חוזקות.
orchestration-tag-too-long = כל חוזקה יכולה להכיל עד { $max } תווים.
orchestration-note = הערות
orchestration-note-example = לדוגמה: טוב בסקירת קוד Rust
orchestration-model-reset = חזרה להגדרה המובנית
orchestration-model-clear = ניקוי

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = כשנשאר מעט שימוש
orchestration-limits-about = כמה מהמגבלה אפשר לנצל לפני שהעבודה עוברת למודל אחר, כדי שלא תיעצר. עבודה שהואצלה עוברת אוטומטית, והמתזמר שואל קודם. ההגדרה זהה בכל המכשירים.
orchestration-limits-worker = עבודה שהואצלה
orchestration-limits-worker-about = כשהניצול מגיע לאחוז הזה, העבודה עוברת אוטומטית למועמד הבא של התפקיד
orchestration-limits-commander-about = כשהניצול מגיע לאחוז הזה, מופיעה בשיחה שאלה אם להעביר למודל אחר
orchestration-limits-default = { "\u2066" }{ $share }%{ "\u2069" } (ברירת המחדל)
