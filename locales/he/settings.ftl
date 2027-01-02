# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = הגדרות
# Under 「設定を探す」, where what was typed finds nothing.
settings-none-found = לא נמצאו הגדרות תואמות.
# Over the agents, each with the model and Effort its new sessions start with.
settings-agents-heading = ברירות מחדל לסשנים חדשים
# The heading over 「既定」 and 「オーケストレーション」.
settings-agents = סוכנים

## 一般

settings-general = כללי
# Under 「一般」 in the list of the settings: whether Ctrl+Enter sends.
settings-general-value-on = שליחה ב-Ctrl+Enter: פועל
settings-general-value-off = שליחה ב-Ctrl+Enter: כבוי
# What 「設定を探す」 finds 「一般」 by, never shown.
settings-general-words = שליחה ב-Ctrl+Enter שורה חדשה מעבר שורה Enter Return

settings-ctrl-enter-send = שליחה ב-Ctrl+Enter
settings-ctrl-enter-send-description = כשההגדרה פועלת, Enter מתחיל שורה חדשה בתיבת ההודעה, ו-Ctrl+Enter (ב-macOS: { "\u2066⌘+Enter\u2069" }) שולח. כשהיא כבויה, Enter שולח, ו-Shift+Enter מתחיל שורה חדשה. ההגדרה הזאת חלה רק במכשיר הזה.
settings-ctrl-enter-send-not-saved = שמירת אופן השליחה נכשלה. { $error }

## 表示

settings-display = תצוגה
# Under 「表示」 in the list of the settings.
settings-display-value = טקסט השיחה: { $size } פיקסלים
# What 「設定を探す」 finds 「表示」 by, never shown.
settings-display-words = גודל הטקסט בשיחה גופן דוגמה איפוס לברירת המחדל

settings-theme = ערכת נושא
settings-theme-description = הצבעים של המסך כולו. עד שבוחרים ערכת נושא, הצבעים הם של תוסף ערכת הנושא המופעל. ההגדרה הזאת חלה רק במכשיר הזה.
# Gasho's own themes. The others go by their names, the same in every language.
settings-theme-gasho = { "\u200F" }Gasho (ברירת המחדל)
settings-theme-light = בהירה
settings-theme-not-saved = שמירת ערכת הנושא נכשלה. { $error }
# On the card of a theme plugin, on the plugins screen.
settings-theme-plugin-note = אפשר לבחור ערכת נושא בהגדרות, תחת "תצוגה".
# What 「設定を探す」 finds 「表示」 by where it has 「テーマ」, besides the themes' names, never shown.
settings-theme-words = ערכת נושא ערכת צבעים צבעים

settings-island-header = הצגת שורת הכותרת כ-Dynamic Island
settings-island-header-description = שורת הכותרת של מסך הסשן צפה מעל השיחה כ-Dynamic Island. בדרך כלל היא מכווצת, והיא נפתחת כשמצביעים עליה. ההגדרה הזאת חלה רק במכשיר הזה.
settings-island-header-not-saved = שמירת ההגדרה של שורת הכותרת נכשלה. { $error }

settings-text-size = גודל הטקסט בשיחה
# In the bubble of the 「i」 beside the title, as the other cards' descriptions are; last, where the setting is kept.
settings-text-size-description = הטקסט של השיחה במסך הסשן. תיבת ההודעה לא משתנה. ההגדרה הזאת חלה רק במכשיר הזה.
settings-text-size-description-plugins = הטקסט של השיחה במסך הסשן והטקסט שקוראים במסכי התוספים. תיבת ההודעה והכפתורים לא משתנים. ההגדרה הזו חלה רק על המכשיר הזה.
# Right after the size, such as 14px.
settings-text-size-standard = { " " }(ברירת מחדל)
settings-text-size-reset = איפוס לברירת המחדל
settings-text-size-smaller = הקטנה
settings-text-size-larger = הגדלה
settings-text-size-sample = דוגמה
settings-text-size-not-saved = שמירת גודל הטקסט נכשלה. { $error }

# The conversation shown as the sample, in Markdown: what a person asks an agent, and its answer.
settings-sample-request = לפעמים אי אפשר ללחוץ על לחצן ההתחברות. צריך לברר למה ולתקן
settings-sample-cause = הסיבה הייתה התנאי שמשבית את הלחצן. כתובת אימייל עם **רווחים** לפניה או אחריה נחשבה לא תקינה.
settings-sample-trimmed = הרווחים שלפני הכתובת ואחריה מוסרים עכשיו לפני הבדיקה
settings-sample-tested = נוספה בדיקה אחת ל-`LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

# What it is read out as.
settings-about = מידע על { $title }

## 通知

settings-notifications = התראות
# Under 「通知」 in the list of the settings: how many kinds this device is notified of.
settings-notifications-on = { $count ->
    [one] פועל · סוג אחד
    [two] פועל · 2 סוגים
   *[other] פועל · { $count } סוגים
}
settings-notifications-off = כבוי
# What 「設定を探す」 finds 「通知」 by, never shown.
settings-notifications-words = פעמון התראות שולחן עבודה התראות במכשיר הזה התראות במסך הבית הסתיים ממתין לך מוכן לקלט שגיאה

settings-notify = התראות במכשיר הזה
settings-notify-description = כל עוד Gasho פועל, התראות המערכת מציגות רק את שם הסשן ואת סוג ההתראה, ולא את תוכן השיחה. כש-Gasho נמצא בחזית, המכשיר הזה לא מקבל התראות. ההגדרה הזאת חלה רק במכשיר הזה.
settings-notify-choose = אחרי ההפעלה אפשר לבחור על מה לקבל התראות.
settings-notify-not-saved = שמירת הגדרות ההתראות נכשלה. { $error }
# { $why }: what the OS says.
settings-notify-not-shown = הצגת התראה במכשיר הזה נכשלה: { $why }

settings-home-notify = התראות במסך הבית
settings-home-notify-description = הסוגים שמופיעים ברשימת ההתראות במסך הבית, במספר שליד "בית" ובפעמונים שבסרגל הצד ובכרטיסיות. התראות מסוגים כבויים עדיין נשמרות. ההגדרה "התראות במכשיר הזה" קובעת אילו התראות יגיעו למכשיר הזה. ההגדרה זהה בכל המכשירים.

# The kinds of notification, and when each comes (src/notify.rs).
settings-notify-done = הסתיים
settings-notify-done-note = כשהסוכן מסיים את התשובה
settings-notify-permission = ממתין לך
settings-notify-permission-note = כשבקשת הרשאה, שאלה או תוכנית ממתינות לתשובה שלך
settings-notify-idle = מוכן לקלט
settings-notify-idle-note = כשאין קלט זמן מה אחרי תשובה
settings-notify-error = שגיאה
settings-notify-error-note = כשסשן נעצר בגלל שגיאה

## The agents' defaults

# Under an agent in the list of the settings, where neither a model nor an Effort is set.
settings-agent-default = ברירת המחדל של { $agent }
# There too, in place of the Effort: the model has no Effort levels.
settings-no-effort = ללא Effort
# What 「設定を探す」 finds Claude Code, Codex and Antigravity, and Qwen Code by, never shown.
settings-claude-words = סוכן ברירת המחדל מודל ברירת המחדל Effort Opus Fable Sonnet Haiku
settings-agent-words = סוכן ברירת המחדל מודל Effort
settings-qwen-words = סוכן ברירת המחדל מודל Effort ללא חשיבה
# Of 「既定」, which has all of the agents' in one category.
settings-defaults-words = סוכן ברירת המחדל מודל Effort מחירים

settings-default-agent = הגדרה כסוכן ברירת המחדל
# 「＋」 is the button that starts a session.
settings-default-agent-claude = הלחצן "+" מתחיל סשן של Claude Code. ההגדרה הזאת נכבית כשסוכן אחר מוגדר כברירת המחדל. ההגדרה זהה בכל המכשירים.
settings-default-agent-other = הלחצן "+" מתחיל סשן של { $agent }, או של Claude Code בשרת עבודה שלא יכול להשתמש ב-{ $agent }. כיבוי ההגדרה מחזיר את Claude Code כברירת המחדל. ההגדרה זהה בכל המכשירים.
# Of the settings in a window of their own, where the agents' defaults are in one category.
settings-defaults-agent = סוכן ברירת המחדל
settings-defaults-agent-description = הסוכן שהלחצן "+" מתחיל. בשרת עבודה שלא יכול להשתמש בסוכן שנבחר, מתחיל Claude Code. ההגדרה זהה בכל המכשירים.
settings-defaults-claude-description = המודל וה-Effort לסשנים חדשים של Claude Code, שהותחלו מהמסך, מתוסף או באמצעות gasho-daemon session launch. אם ה-Effort לא קיים במודל, הסשן מתחיל עם הקרוב ביותר שיש במודל. אחרי שסשן מתחיל, אפשר להחליף את שניהם בתיבת ההודעה. לא חל על פתיחה מחדש או על פיצול של סשן. ההגדרה זהה בכל המכשירים.
settings-defaults-pick-model = בחירת מודל
settings-defaults-models = מודלים של { $agent }
settings-defaults-price = קלט { "\u2066" }${ $input }{ "\u2069" } · פלט { "\u2066" }${ $output }{ "\u2069" }
settings-defaults-model-missing = המודל { $model } { $why }.

settings-claude-model-description = המודל לסשנים חדשים של Claude Code, שהותחלו מהמסך, מתוסף או באמצעות gasho-daemon session launch. אחרי שסשן מתחיל, אפשר להחליף את המודל שלו בתיבת ההודעה. לא חל על פתיחה מחדש או על פיצול של סשן. ההגדרה זהה בכל המכשירים.
settings-claude-effort-description = ה-Effort לסשנים חדשים של Claude Code. אם הוא לא קיים במודל, הסשן מתחיל עם הקרוב ביותר שיש במודל. לא חל על פתיחה מחדש או על פיצול של סשן. ההגדרה זהה בכל המכשירים.
# Of an agent whose gasho-daemon leaves out an Effort the model does not have (Codex).
settings-agent-model-description = המודל וה-Effort לסשנים חדשים של { $agent }, שהותחלו מהמסך, מתוסף או באמצעות gasho-daemon session launch. אם אחד מהם לא קיים ב-{ $agent } שבשרת העבודה, הסשן מתחיל בלעדיו, והדבר מצוין במסך. לא חל על פתיחה מחדש או על פיצול של סשן. ההגדרה זהה בכל המכשירים.
# Of one whose gasho-daemon takes a near one instead (Antigravity, Qwen Code).
settings-agent-model-description-near = המודל וה-Effort לסשנים חדשים של { $agent }, שהותחלו מהמסך, מתוסף או באמצעות gasho-daemon session launch. אם המודל לא קיים ב-{ $agent } שבשרת העבודה, הסשן מתחיל בלעדיו. אם ה-Effort לא קיים במודל, נבחר הקרוב ביותר. בשני המקרים הדבר מצוין במסך. לא חל על פתיחה מחדש או על פיצול של סשן. ההגדרה זהה בכל המכשירים.

# Under 「既定」 among the models: what the agent itself is set to is used.
settings-model-own = לפי ההגדרה של { $agent } בשרת העבודה
# Under a model set as the default that is not in the list.
settings-model-not-listed = לא ברשימה
settings-model-not-anywhere = לא ברשימה של אף שרת עבודה
settings-model-not-on-pro = לא זמין במסלול Pro
# The last of the models: opens and closes the rest of them.
settings-more-models = מודלים אחרים
settings-no-fable-on-pro = לא ניתן להשתמש ב-Fable בשרת עבודה במסלול Pro. גם אם Fable הוא מודל ברירת המחדל, הסשנים שם מתחילים עם מודל ברירת המחדל של Claude Code.
settings-no-models-yet = אחרי פתיחת סשן של { $agent }, אפשר לבחור כאן מתוך המודלים של { $agent }.

# Under the Effort levels, where 「既定」 is picked.
settings-claude-effort-own = מתחיל לפי ההגדרה של Claude Code בשרת העבודה (effortLevel).
settings-agent-effort-own = מתחיל לפי ההגדרה של { $agent }.
settings-model-without-effort = ל-{ $model } אין רמות Effort.
# The Effort levels that are not Claude Code's, and what each does. 「思考なし」 is one's name.
settings-effort-none = ללא חשיבה
settings-effort-none-note = עונה בלי לחשוב
settings-effort-minimal-note = עונה כמעט בלי לחשוב
settings-effort-ultra-note = חושב הכי הרבה ומחלק את העבודה בעצמו

# Why what is set will not be used as it is.
settings-default-model-gone = מודל ברירת המחדל "{ $model }" לא מופיע ברשימה של { $agent } באף שרת עבודה. הסשנים מתחילים במקומו עם מודל ברירת המחדל של { $agent }.
settings-default-effort-without = ל-{ $model } אין רמות Effort. הסשנים מתחילים בלי ה-Effort שהוגדר כברירת מחדל ("{ $effort }").
settings-default-effort-near = ה-Effort שהוגדר כברירת מחדל ("{ $effort }") לא קיים ב-{ $model }. הסשנים מתחילים עם הקרוב ביותר שיש בו.
settings-default-effort-not-on-model = ה-Effort שהוגדר כברירת מחדל ("{ $effort }") לא זמין ב-{ $model }. הסשנים מתחילים במקומו עם Effort ברירת המחדל של { $agent }.
settings-default-effort-not-on-any = ה-Effort שהוגדר כברירת מחדל ("{ $effort }") לא זמין באף מודל של { $agent }. הסשנים מתחילים במקומו עם Effort ברירת המחדל של { $agent }.

## サイドバー

settings-sidebar = סרגל הצד
# Under 「サイドバー」 in the list of the settings: the headings for the worktrees, or the items of the sidebar and those
# hidden from it.
settings-sidebar-value-no-headings = אין כותרות ל-worktrees
settings-sidebar-value-headings = { $count ->
    [one] כותרת אחת ל-worktrees
    [two] 2 כותרות ל-worktrees
   *[other] { $count } כותרות ל-worktrees
}
settings-sidebar-value-items = { $count ->
    [one] פריט אחד · מוסתרים: { $hidden }
    [two] 2 פריטים · מוסתרים: { $hidden }
   *[other] { $count } פריטים · מוסתרים: { $hidden }
}
# What 「設定を探す」 finds 「サイドバー」 by, never shown.
settings-sidebar-words = כותרות ל-worktrees סטטוסים משלך פריטים בסרגל הצד שינוי הסדר כלים נוספים החזרת הסדר המקורי

# How the items show: with their names, or as tiles with their icon alone.
settings-item-look = תצוגת הפריטים בסרגל הצד
settings-item-look-description = איך מוצגים הפריטים בראש סרגל הצד, מ"בית" ועד "הגדרות". ההגדרה הזאת חלה רק במכשיר הזה.
settings-item-look-names = עם שמות
# Beside 名前も出す.
settings-item-look-standard = { " " }(ברירת מחדל)
settings-item-look-tiles = סמלים בלבד
settings-item-look-not-saved = שמירת תצוגת הפריטים בסרגל הצד נכשלה. { $error }
# What 「設定を探す」 finds 「サイドバー」 by too, never shown.
settings-item-look-words = תצוגת הפריטים בסרגל הצד עם שמות סמלים בלבד אריחים

settings-items = פריטים בסרגל הצד
settings-items-description = אפשר לשנות את הסדר בגרירה או במקשי ↑↓. כיבוי של פריט שתוסף הוסיף מסתיר אותו מסרגל הצד, ואז אפשר לפתוח אותו מתוך "כלים נוספים" שמעל "הגדרות". ההגדרה זהה בכל המכשירים.
settings-items-reset = החזרת הסדר המקורי
settings-items-drag = גרירה לשינוי הסדר
# { $item }: the item's name.
settings-items-show = הצגת { $item } בסרגל הצד
# Under an item's name: whose it is, Gasho's or a plugin's, and whether it is hidden.
settings-items-of-gasho = חלק מ-Gasho
settings-items-of-plugin = תוסף { $plugin }
settings-items-of-plugin-hidden = תוסף { $plugin } · בתוך "כלים נוספים"
# The rows that stay last, 「その他のツール」 with the hidden items in it and 「設定」, and what is under their names.
settings-items-more = כלים נוספים
settings-items-more-holds = { $count ->
    [one] מכיל פריט מוסתר אחד. תמיד מעל "הגדרות"
    [two] מכיל 2 פריטים מוסתרים. תמיד מעל "הגדרות"
   *[other] מכיל { $count } פריטים מוסתרים. תמיד מעל "הגדרות"
}
settings-items-more-empty = מופיע רק כשיש פריטים מוסתרים
settings-items-last = תמיד אחרון

settings-headings = כותרות ל-worktrees
# 「手で決めた状態」 is one of the ways to group the worktrees, in the menu of their list in the sidebar, and 「その他」
# the last heading, of the worktrees put under none.
settings-headings-description = הכותרות שמופיעות כשסרגל הצד מקבץ את ה-worktrees לפי "סטטוסים משלך". כדי לראות אותן בסדר הזה, יש לפתוח את תפריט ▤ של רשימת ה-worktrees בסרגל הצד ולקבץ לפי "סטטוסים משלך". גרירת worktree אל כותרת מכניסה אותו תחתיה. worktrees שלא הוכנסו תחת כותרת, וכאלה שהכותרת שלהם נמחקה, מופיעים בסוף תחת "אחר". הכותרות, וה-worktrees שתחתיהן, זהים בכל המכשירים.
settings-headings-count = { $count ->
    [one] כותרת אחת
    [two] 2 כותרות
   *[other] { $count } כותרות
}
settings-headings-none = אין עדיין כותרות. כל ה-worktrees מופיעים תחת "אחר".
settings-headings-add = הוספת כותרת
settings-headings-delete = מחיקה
settings-headings-too-long = שם של כותרת יכול להכיל עד { $max } תווים.
# Tooltips of the arrows that move a heading, or an item of the sidebar.
settings-move-up = העברה למעלה
settings-move-down = העברה למטה

## プラグイン

settings-plugins = תוספים
# What 「設定を探す」 finds 「プラグイン」 by, besides the plugins' names and their settings', never shown.
settings-plugins-words = הגדרות של תוספים
# Of 「オーケストレーション」.
settings-orchestration-words = מתזמר תפקידים מודלים מועמדים Effort הוספת תפקיד מעט שימוש מגבלות החוזקות של המודלים איפוס לברירת המחדל

## バージョン

settings-versions = גרסאות
# What 「設定を探す」 finds 「バージョン」 by, never shown.
settings-versions-words = גרסאות גרסה gasho-hub gasho-daemon gasho-gpui ממשק API לתוספים העתקה עדכון
settings-versions-hub = שרת Gasho (gasho-hub)
settings-versions-build = ה-build של האפליקציה
settings-versions-plugin-api = ממשק API לתוספים
# { $name }: a working server.
settings-versions-daemon = gasho-daemon ({ $name })
# Beside a working server's version.
settings-versions-plugin-api-of = ממשק API לתוספים { $version }
# A line of what is copied: { $version } is such as gasho-hub: 1.82.0, and { $details } what is said beside it.
settings-versions-line = { "\u200F" }{ $version } ({ $details })
settings-versions-copy = העתקת הגרסאות
settings-versions-copied = הועתק
# Beside a version: a newer one, which can be updated to from Gasho, or not.
settings-versions-update = אפשר לעדכן ל-{ $version }
settings-versions-newer = יצאה גרסה { $version }
# Their tooltip.
settings-versions-open-updates = פתיחת העדכונים במסך המכשירים

## ログ

settings-logs = לוגים
settings-logs-words = לוג רישום שגיאה אזהרה ייצוא
settings-logs-source = הלוג המוצג
settings-logs-level = רמה
settings-logs-level-all = כל הרמות
settings-logs-level-info = מידע ומעלה
settings-logs-level-warn = אזהרות ומעלה
settings-logs-level-error = שגיאות בלבד
settings-logs-since = היום הראשון
settings-logs-since-all = מההתחלה
settings-logs-since-day = החל מ: { $day }
settings-logs-until = היום האחרון
settings-logs-until-all = עד החדש ביותר
settings-logs-until-day = עד: { $day }
settings-logs-search = סינון לפי מילים
settings-logs-refresh = טעינה מחדש
settings-logs-export = ייצוא
settings-logs-offline = אי אפשר לקרוא את הלוג כי אין חיבור.
settings-logs-outdated = כדי לקרוא את הלוג יש לעדכן: { $programs }
settings-logs-off = שמירת הלוג כבויה בהגדרות.
settings-logs-unreadable = קריאת הלוג נכשלה.
settings-logs-no-answer = לא הגיעה תשובה.
settings-logs-none = אין שורות מתאימות.
settings-logs-empty = אין עדיין לוגים.
settings-logs-end = אין לוגים ישנים יותר.
settings-logs-searched = אין שורות מתאימות עד כאן.
settings-logs-search-on = המשך החיפוש
settings-logs-skipped = שורות שלא ניתן היה לקרוא: { $count }
settings-logs-saved = נשמר: { $file }
settings-logs-not-saved = השמירה נכשלה: { $error }

## モニタ

settings-monitor = ניטור
settings-monitor-words = חומרה ניטור מעבד זיכרון דיסק רשת עומס שימוש CPU GPU
settings-monitor-every = מתעדכן כל 2 שניות
settings-monitor-outdated = אחרי עדכון של gasho-daemon ושל שרת Gasho הערכים יופיעו כאן.
settings-monitor-outdated-direct = אחרי עדכון של gasho-daemon הערכים יופיעו כאן.
settings-monitor-behind = העדכון מושהה כל עוד החלון נמצא מאחורי חלון אחר.
settings-monitor-stopped = העדכון נעצר.
settings-monitor-cores = { $count ->
    [one] ליבה אחת
    [two] 2 ליבות
   *[other] { $count } ליבות
}
settings-monitor-load = עומס { $load }
settings-monitor-disk = דיסק
settings-monitor-network = רשת
settings-monitor-read = קריאה { $speed }
settings-monitor-written = כתיבה { $speed }
settings-monitor-received = התקבל { $speed }
settings-monitor-sent = נשלח { $speed }
settings-monitor-speed = { $amount }/שנ׳
settings-monitor-highest = שיא { $speed }
settings-monitor-graph = 5 הדקות האחרונות: { $values }
settings-monitor-range = מ-{ $low } עד { $high }
settings-monitor-gpus-unreadable = אי אפשר לקרוא את ערכי ה-GPU
settings-monitor-no-gpu = אין GPU
settings-monitor-gpu-driver = אי אפשר לקרוא את אחוז השימוש כי nvidia-smi לא זמין
settings-monitor-gpu-permission = אי אפשר לקרוא את אחוז השימוש בלי הרשאה
settings-monitor-gpu-unsupported = אי אפשר לקרוא את אחוז השימוש של ה-GPU הזה
settings-monitor-unreadable = אי אפשר לקרוא
settings-monitor-disk-space-unreadable = אי אפשר לקרוא את השטח שבשימוש
settings-monitor-disk-speed-unreadable = אי אפשר לקרוא את מהירות הקריאה והכתיבה

## Errors

settings-file-missing = קובץ ההגדרות לא נמצא.
# A change of the headings. { $error } is one of the two below, or why the Gasho server refused.
settings-not-saved = השמירה נכשלה: { $error }
settings-refused = שרת Gasho דחה את הבקשה.
settings-no-answer = לא התקבלה תשובה.
