# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = הסתיים
# The agent ended the turn by asking something.
turns-state-ask = שאלה
# The agent waits for the person's answer.
turns-state-wait = ממתין
turns-state-working = בעבודה
# The agent ended the turn, and something still goes on.
turns-state-progress = בתהליך
# A message a Reaction posted.
turns-state-post = פרסום

## What the message box says while it is empty

# In the conversation of a new Reaction: it is made from what is written.
turns-placeholder-reaction = מה לעשות, ומתי
turns-placeholder-next = שליחת הנחיית המשך
turns-placeholder-next-number = השליחה תתחיל את סבב { $turn } ותעבור לסבב האחרון
turns-placeholder-interrupt = שליחת הנחיה במהלך העבודה
turns-placeholder-interrupt-number = השליחה תתווסף לעבודה בסבב { $turn }
turns-placeholder-after-work = הנחיה לשליחה אחרי העבודה הזאת
turns-placeholder-after-work-number = השליחה תתחיל את סבב { $turn } אחרי העבודה הזאת

## The button to the latest turn, over the message box

turns-latest = חזרה לסבב האחרון ({ $turn })
turns-latest-working = סבב { $turn } בעבודה · הצגה
# It ended by asking something.
turns-latest-ask = בסבב { $turn } יש שאלה אליך · הצגה
turns-latest-done = סבב { $turn } הסתיים · הצגה

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count ->
    [one] סבב קודם אחד
    [two] 2 סבבים קודמים
   *[other] { $count } סבבים קודמים
}
turns-preview = סבב { $turn } · { $from } ← { $to }
# { $state }: one of turns-state-….
turns-preview-state = סבב { $turn } · { $state } · { $from } ← { $to }
turns-preview-prompt = ממך: { $prompt }

## The list of the turns

# The button that opens it.
turns-list = רשימה
turns-list-all = { $count ->
    [one] סבב אחד, מהחדש לישן
    [two] 2 סבבים, מהחדש לישן
   *[other] { $count } סבבים, מהחדש לישן
}
# Those that have the words looked for.
turns-list-found = { $count ->
    [one] סבב אחד
    [two] 2 סבבים
   *[other] { $count } סבבים
}
turns-list-none = אין סבבים תואמים
# Between two turns, an hour apart or more.
turns-list-gap = — אין פעילות בין { $from } ל-{ $to }

## A turn's page

# Over what the person sent.
turns-heading = סבב { $turn } · ממך
turns-heading-at = סבב { $turn } · ממך · { $time }
# Over what a Reaction posted. { $name }: the Reaction's.
turns-heading-post = סבב { $turn } · { $name } רץ · { $time }
# A Reaction's post in the list of the turns: what happened, and which Reaction it is of.
turns-post-event = אירוע: { $event }
turns-post-ran = { $name } רץ
# To the page of the turn that asked.
turns-answers-ask = תשובה לשאלה שבסבב { $turn }
# To the page of the turn that answers, { $prompt } its prompt.
turns-answered-by = התשובה שלך: "{ $prompt }" (סבב { $turn })
# When the turn ended, and how long it took.
turns-took = { $time } · { $minutes } דק׳
# Over what the person sent while the agent worked.
turns-added = נוסף
turns-added-at = נוסף · התקבל בשעה { $time }
# Between what the agent said before a Stop hook, and what it went on to say.
turns-stop-hook = העבודה נמשכה בעקבות Stop hook
# How much of the turn the page leaves out, and the button that shows it.
turns-steps-hidden = לא מוצגות: { $said ->
    [one] הודעה אחת במהלך העבודה
    [two] 2 הודעות במהלך העבודה
   *[other] { $said } הודעות במהלך העבודה
} { $tools ->
    [one] וקריאה אחת לכלי
    [two] ו-2 קריאות לכלים
   *[other] ו-{ $tools } קריאות לכלים
}
turns-steps-show = הצגה
turns-steps-hide = הסתרה

## A turn just sent, or under way

turns-sent-sending = שולח…
turns-sent-starting = מתחיל לעבוד…
# { $call }: the number of the tool call under way, from 1.
turns-working-tool = בעבודה · קריאה מס׳ { $call } לכלי
turns-answer-comes = התשובה תופיע כאן כשהעבודה תסתיים.
# How long follows, such as 1:05.

## The person's answers to the agent's requests, each after its time (src/turns.rs)

# { $what }: what the agent asked for, such as Bash git push.
turns-answer-allow = אושר: { $what }
turns-answer-always = אושר מעתה והלאה: { $what }
turns-answer-deny = נדחה: { $what }
turns-answer-question = ניתנה תשובה לשאלה: { $what }
turns-answer-approve = התוכנית אושרה
turns-answer-revise = התבקשו שינויים בתוכנית: { $what }

## Skills

# Before a skill's name and arguments, on the line of a step.
turns-skill = מיומנות
turns-skill-started = המיומנות { $skill } הופעלה
# In place of the tool Claude Code asks for a plan to be approved with, where the calls of tools are listed.
turns-plan-presented = הוצגה תוכנית
# Before the names of those used in the turn.
turns-skills-used = מיומנויות שהופעלו
turns-skill-by-person = הוקלדה על ידך
turns-skill-by-claude = הופעלה על ידי Claude
# Before the arguments the skill was given.
turns-skill-args = ארגומנטים
# From when the skill began until the next one, or the end of the turn.
turns-skill-tools = { $count ->
    [one] קריאה אחת לכלי בזמן ההפעלה
    [two] 2 קריאות לכלים בזמן ההפעלה
   *[other] { $count } קריאות לכלים בזמן ההפעלה
}
# { $skill } is drawn as a tag.
turns-skill-using = מיומנות בשימוש: { $skill }
turns-skill-using-since = מיומנות בשימוש: { $skill } · מאז { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = יוצר תשובה
turns-reply-complete = הסתיים
turns-reply-error = שגיאה
turns-reply-cancelled = הופסק
# In a card's header while the agent waits: when it began to.
turns-working-since = בעבודה · מאז { $time }
# On the ✦ before a turn's heading.
turns-reply-haiku = הכותרת נכתבה על ידי Haiku
turns-reply-regenerate = יצירה מחדש
# { $error }: a sentence, such as turns-reply-not-sent.
turns-reply-not-regenerated = יצירת התשובה מחדש נכשלה: { $error }
turns-reply-not-sent = שליחת ההנחיה נכשלה.
turns-reply-maybe-sent = ייתכן שההנחיה לא נשלחה. אם היא לא מופיעה בשיחה, יש לנסות שוב.
# On the mark CVP by a model's name. { $tier }: Defense Access, for one.
turns-cvp = CVP ({ $tier })
turns-cvp-account = מצב CVP מופעל בהגדרות החשבון
turns-cvp-on = מצב CVP פעיל

## What the agent does while it works

# Over what it said last, or what it waits for.
turns-now = כרגע
turns-awaiting-what = ממתין ל:
# Over what the agent does once that is over.
turns-awaiting-then = לאחר מכן:
# Over what the agent wrote, where it has no first line to show.
turns-told = מה שנכתב
turns-activity-empty = עדיין לא נעשה דבר
# The agent waits for something, not for the person.
turns-activity-waiting = בהמתנה
turns-activity-more = { $count ->
    [one] עוד פעולה אחת
    [two] עוד 2 פעולות
   *[other] עוד { $count } פעולות
}
turns-activity-less = הצגת פחות

## Its steps, and the tool calls in them

turns-steps = שלבים
turns-steps-done = הסתיימו { $done } מתוך { $count }
# Over the steps beside a card, and the step now of all of them where there is little room.
turns-waiting-steps = שלבים
turns-waiting-steps-at = שלב { $step } מתוך { $steps }
turns-step-tools = { $count ->
    [one] קריאה אחת לכלי
    [two] 2 קריאות לכלים
   *[other] { $count } קריאות לכלים
}
turns-step-errors = { $count ->
    [one] שגיאה אחת
    [two] 2 שגיאות
   *[other] { $count } שגיאות
}
turns-step-running = פועל
# Under way, while the session waits for an answer.
turns-step-asking = ממתין לך
turns-step-success = הצליח
turns-step-error = שגיאה
turns-step-stopped = נעצר
turns-step-no-result = אין תוצאה
# Over what the agent said on the way.
turns-step-said = הודעה במהלך העבודה
# Over a skill's arguments.
turns-step-args = ארגומנטים
turns-step-no-args = (ללא)

## What runs in the background

turns-background = פועל ברקע
# Under the reply of a turn that is over.
turns-background-still = עדיין פועל
turns-task-monitor = ניטור
turns-task-agent = תת־סוכן
turns-task-workflow = תהליך עבודה
turns-task-shell = פקודת shell
# After one of those: how long it has run.
turns-task-since = כבר { $time }
turns-task-stop = עצירה
turns-task-stopping = עוצר…
turns-task-stop-tip = העצירה נעשית ברשימת המשימות של Claude Code, והיא נמסרת ל-Claude
