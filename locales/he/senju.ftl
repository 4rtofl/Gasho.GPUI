# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

# The levels: only looking at the screen, or using the mouse and the keyboard too; and one this app does not know.
senju-level-view = צפייה
senju-level-operate = שליטה
senju-level-use = שימוש
senju-level-view-note = צילום המסך והגדלת התמונה
senju-level-operate-note = לחיצה, הקלדה, גלילה ועוד (כולל צפייה)
# { $session }: a session’s name, and { $machine } its working server’s.
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = הרשאה למסך
senju-ask-view = צפייה במסך של { $device }
senju-ask-operate = שליטה במסך של { $device }
senju-ask-use = שימוש במסך של { $device }
senju-ask-operate-note = שליטה כוללת גם צפייה.
senju-ask-held = כרגע השליטה אצל "{ $session }". אם היא תועבר לסשן הזה, הסשן ההוא יאבד אותה.
# The answers, each with what it says under the pointer.
senju-answer-once = רק הפעם
senju-answer-once-tip = אישור לפעם הזאת בלבד
senju-answer-session = לסשן הזה
senju-answer-session-view-tip = צפייה במסך עד סוף הסשן הזה
senju-answer-session-operate-tip = שליטה במסך עד סוף הסשן הזה
senju-answer-session-use-tip = שימוש במסך עד סוף הסשן הזה
senju-answer-move = העברה לסשן הזה
senju-answer-move-tip = השליטה תועבר לסשן הזה
senju-ask-refuse = דחייה
senju-ask-refuse-tip = הבקשה תידחה ולא תופיע שוב בסשן הזה. מה שנכתב כאן יימסר ל-{ $agent }.

## What a session is allowed, on its card on the home

senju-revoke = ביטול ההרשאה
# The button that opens the dialog below.
senju-grant = מתן הרשאה למסך
senju-not-revoked = ביטול ההרשאה נכשל.
senju-connection-lost = החיבור נותק, ולכן התוצאה אינה ידועה.

## The dialog that allows a session a screen

senju-grant-heading = מתן הרשאה למסך
senju-grant-note = הסשן הזה יוכל להשתמש במסך של המכשיר שנבחר עד שהסשן יסתיים. אפשר לבטל את ההרשאה בכל עת בכרטיס של הסשן.
senju-grant-device = מכשיר
senju-grant-no-device = אין מכשירים עם Senju.
# { $policy }: one of the settings below, such as senju-policy-off.
senju-grant-device-off = ההגדרה במכשיר היא "{ $policy }"
senju-grant-level = מה מותר לעשות
senju-grant-moves = כרגע השליטה אצל "{ $session }". אחרי האישור היא תעבור לסשן הזה.
senju-grant-confirm = אישור
senju-grant-move = העברה מ-{ $session }
senju-not-granted = מתן ההרשאה נכשל.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
# How it stands, beside common-offline and common-connected.
senju-stopped = נעצר
senju-needs-human = נדרשת פעולה ליד המכשיר
senju-stopped-note = מתג העצירה מופעל. כל הקריאות לכלי המסך נדחות, וההרשאות שניתנו בוטלו.
# { $session } is drawn brighter.
senju-operator = הסשן ששולט: { $session }
senju-policy-heading = מה מותר לסשנים
senju-policy-off = לא לאפשר
senju-policy-off-note = אף סשן לא יכול להשתמש בו, וגם לא תופיע בקשה
senju-policy-ask = לשאול תמיד
senju-policy-ask-note = שואל בכל סשן, גם על צפייה וגם על שליטה
senju-policy-view = לאפשר צפייה
senju-policy-view-note = מאשר צפייה בלי לשאול, ושואל על שליטה
senju-policy-operate = לאפשר שליטה
senju-policy-operate-note = מאשר גם צפייה וגם שליטה בלי לשאול
