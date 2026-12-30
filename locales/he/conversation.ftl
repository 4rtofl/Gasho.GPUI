# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

# On the line the calls of tools in a row are folded into.
conversation-tools = { $count ->
    [one] קריאה אחת לכלי
    [two] 2 קריאות לכלים
   *[other] { $count } קריאות לכלים
}
conversation-tool-input = קלט
# Over what a tool gave back, and how long it is.
conversation-tool-result = { $count ->
    [one] תוצאה (תו אחד)
    [two] תוצאה (2 תווים)
   *[other] תוצאה ({ $count } תווים)
}
conversation-tool-error = { $count ->
    [one] שגיאה (תו אחד)
    [two] שגיאה (2 תווים)
   *[other] שגיאה ({ $count } תווים)
}
# Over what a tool gave back where its length is not said: it has not come yet, or a skill began.
conversation-tool-result-label = תוצאה
conversation-tool-no-result = (אין עדיין)
conversation-tool-no-output = (אין פלט)
# At the end of a call's line, when it failed.
conversation-tool-failed = שגיאה
# At the end of the line the calls are folded into: how many failed.
conversation-tools-failed = { $count ->
    [one] שגיאה אחת
    [two] 2 שגיאות
   *[other] { $count } שגיאות
}
# Over what a subagent was told, and what it did.
conversation-subagent = תת־סוכן
# The button over a block of code, and what it says once pressed.
conversation-copy = העתקה
conversation-copied = הועתק

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = שרת העבודה "{ $server }" לא מחובר. ההמשך ייטען אחרי שהוא יתחבר.
conversation-not-loaded = טעינת השיחה נכשלה: { $error }
conversation-empty = אין עדיין הודעות
conversation-loading-older = טוען הודעות קודמות…

## Lines of the conversation

# In place of what cannot be read.
conversation-unreadable = לא ניתן להציג את השורה הזאת
conversation-interrupted = הופסק
# Claude Code put a summary in place of the conversation before it.
conversation-summarized = השיחה סוכמה
# On a link that is not opened.
conversation-link-disabled = הקישור הושבת מטעמי בטיחות

## What the person sent

# Over the list of the messages sent.
conversation-sent = ההודעות ששלחת
# In place of an image that was sent.
conversation-image = תמונה
# Under a message, or a shell command, that waits or is on its way.
conversation-pending-command = ממתין להרצה (כשהעבודה תסתיים)
conversation-pending-running = בהרצה…
conversation-pending-message = ממתין לשליחה (כשהעבודה תסתיים)
conversation-pending-step = ממתין לשליחה (אחרי השלב הנוכחי)

## Files and images

# On a file or an image, by its name or its path.
conversation-press-to-show = { $name } (לחיצה להצגה)
conversation-press-to-save = { $name } (לחיצה לשמירה)
conversation-press-to-enlarge = { $name } (לחיצה להגדלה)
conversation-files-offline = שרת העבודה לא מחובר, ולכן לא ניתן לשמור קבצים.
conversation-media-offline = שרת העבודה לא מחובר, ולכן לא ניתן להציג תמונות וסרטונים.
conversation-media-files-offline = שרת העבודה לא מחובר, ולכן לא ניתן להציג תמונות וסרטונים או לשמור קבצים.
# Why the files Claude sent did not come. { $error }: what the tool said, or conversation-no-reason.
conversation-files-not-sent = השליחה נכשלה: { $error }
conversation-no-reason = (לא נרשמה סיבה)
# An image that is a link in the text. { $name }: what it shows, or its address.
conversation-image-named = תמונה: { $name }
# In an image's place, { $name } in bold. { $type }: image/heic, or conversation-type-unknown.
conversation-image-unsupported = { $name }: לא ניתן להציג את הפורמט הזה ({ $type })
conversation-image-missing = { $name }: לא ניתן להציג (ייתכן שהקובץ נמחק או הועבר)
conversation-type-unknown = סוג לא ידוע

## An image over the whole window

conversation-viewer-previous = הקודם (→)
conversation-viewer-next = הבא (←)
conversation-viewer-unsupported = לא ניתן להציג את הפורמט הזה ({ $type })
conversation-viewer-missing = לא ניתן להציג (ייתכן שהקובץ נמחק או הועבר)
conversation-viewer-unreadable = קריאת התמונה נכשלה. ייתכן שהקובץ כבר לא קיים, או ששרת העבודה לא מחובר.
# On how large the image is shown, such as 80%.
conversation-viewer-scale = זום
conversation-viewer-fit = התאמה
conversation-viewer-fit-tip = התאמת הגודל כך שכל התמונה תוצג

## The sessions an orchestrator handed work to (src/ui/trial/subtasks.rs).

# Over the list of those at work, in the orchestrator's conversation.
conversation-subtasks = עבודות שהואצלו
# The buttons of one of them: its conversation in the panel beside, and its work stopped.
conversation-subtask-open = פתיחה
conversation-subtask-stop = עצירה
conversation-subtask-stopping = עוצר…
conversation-subtask-stop-tip = הפסקת העבודה הזאת. השיחה שלה נשמרת, ואפשר לפתוח אותה אחר כך
# Why one goes on, where nothing more is told.
conversation-subtask-not-stopped = העצירה נכשלה
# In the panel: opens its conversation over the whole window.
conversation-subtask-full = פתיחה במסך מלא
# On the line of where they were handed out.
conversation-subtasks-given = { $count ->
    [one] הואצלה עבודה אחת
    [two] הואצלו 2 עבודות
   *[other] הואצלו { $count } עבודות
}
# How each goes, at the end of its row.
conversation-subtask-working = בעבודה
conversation-subtask-done = הסתיים
conversation-subtask-stopped = נעצר
# It failed, or was stopped.
conversation-subtask-unfinished = לא הושלם
conversation-subtask-not-started = ההתחלה נכשלה: { $error }
conversation-subtasks-used = סוכנים שקיבלו עבודה
conversation-subtasks-more = { $count ->
    [one] עוד סוכן אחד
    [two] עוד 2 סוכנים
   *[other] עוד { $count } סוכנים
}
