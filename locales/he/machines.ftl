# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = אפשר לעדכן את Gasho App
machines-can-update-both =
    { $count ->
        [one] אפשר לעדכן את Gasho App ומחשב אחד
        [two] אפשר לעדכן את Gasho App ושני מחשבים
       *[other] אפשר לעדכן את Gasho App ו-{ $count } מחשבים
    }
machines-can-update =
    { $count ->
        [one] אפשר לעדכן מחשב אחד
        [two] אפשר לעדכן שני מחשבים
       *[other] אפשר לעדכן { $count } מחשבים
    }
machines-update-all = עדכון הכול
machines-checking = בודק אם יש גרסאות חדשות
machines-all-latest = הכול מעודכן
machines-updating = מתעדכן
machines-restarting = מופעל מחדש
machines-coming = מתקין את Daemon

## The page of a machine

machines-not-reached = אם החשמל והרשת תקינים, יש להפעיל מחדש את Daemon.
machines-restart = הפעלה מחדש של Daemon
machines-software = תוכנות
machines-screen = שליטה במסך
machines-connection = חיבור וגרסאות
machines-edit = עריכה
machines-unregister-title = לבטל את הרישום של "{ $name }"?

## The devices that are no machine

machines-devices = מכשירים אחרים
machines-device-add = הוספת מכשיר
machines-devices-none = אין מכשירים רשומים.
machines-device-add-title = הוספת מכשיר
machines-device-add-note = יש לפתוח את Gasho במכשיר החדש ולהזין את כתובת שרת הממסר ואת הקוד הזה.
machines-device-address = כתובת
machines-device-code = קוד רישום

## Updating (src/ui/trial/update_together.rs)

machines-update-to = לעדכן לגרסה { $version }?
machines-update-one = לעדכן את { $name } לגרסה { $version }?
machines-update-one-close = לעדכן את { $name } לגרסה { $version }?
machines-update-lock = לא ניתן להשתמש ב-Gasho עד שהעדכון יסתיים (דקה או שתיים).
machines-update-goes-on = הסשנים ממשיכים לפעול.
machines-update-app-last = { "\u200F" }Gasho App ייפתח מחדש בסוף.

## The category of the settings (src/ui/settings/nav.rs)

machines-words = מחשבים עדכון Gasho App Daemon Senju סוכנים התחברות קוד רישום
