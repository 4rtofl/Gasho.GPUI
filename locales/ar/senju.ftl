# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

# The levels: only looking at the screen, or using the mouse and the keyboard too; and one this app does not know.
senju-level-view = عرض
senju-level-operate = تحكّم
senju-level-use = استخدام
senju-level-view-note = التقاط صور للشاشة وتكبيرها
senju-level-operate-note = النقر والكتابة والتمرير وغير ذلك (يشمل العرض)
# { $session }: a session’s name, and { $machine } its working server’s.
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = إذن استخدام الشاشة
senju-ask-view = عرض شاشة { $device }
senju-ask-operate = التحكّم في شاشة { $device }
senju-ask-use = استخدام شاشة { $device }
senju-ask-operate-note = التحكّم يشمل العرض.
senju-ask-held = تتحكّم «{ $session }» في الشاشة الآن. إذا نقلت التحكّم إلى هذه الجلسة، فستفقده تلك الجلسة.
# The answers, each with what it says under the pointer.
senju-answer-once = هذه المرة فقط
senju-answer-once-tip = السماح بذلك هذه المرة فقط
senju-answer-session = طوال هذه الجلسة
senju-answer-session-view-tip = عرض الشاشة حتى نهاية هذه الجلسة
senju-answer-session-operate-tip = التحكّم في الشاشة حتى نهاية هذه الجلسة
senju-answer-session-use-tip = استخدام الشاشة حتى نهاية هذه الجلسة
senju-answer-move = نقل إلى هذه الجلسة
senju-answer-move-tip = نقل التحكّم إلى هذه الجلسة
senju-ask-refuse = رفض
senju-ask-refuse-tip = رفض الطلب وعدم السؤال مجددًا في هذه الجلسة. يصل ما تكتبه معه إلى { $agent }.

## What a session is allowed, on its card on the home

senju-revoke = إلغاء الإذن
# The button that opens the dialog below.
senju-grant = السماح بشاشة
senju-not-revoked = تعذّر إلغاء الإذن.
senju-connection-lost = انقطع الاتصال، فتعذّر التأكد من النتيجة.

## The dialog that allows a session a screen

senju-grant-heading = السماح بشاشة
senju-grant-note = يتيح لهذه الجلسة استخدام شاشة الجهاز الذي تختاره حتى تنتهي الجلسة. يمكنك إلغاء الإذن في أي وقت من بطاقة الجلسة.
senju-grant-device = الجهاز
senju-grant-no-device = لا توجد أجهزة عليها Senju.
# { $policy }: one of the settings below, such as senju-policy-off.
senju-grant-device-off = إعداد الجهاز هو «{ $policy }»
senju-grant-level = ما يمكن فعله
senju-grant-moves = تتحكّم «{ $session }» في الشاشة الآن. إذا سمحت بذلك، فسينتقل التحكّم إلى هذه الجلسة.
senju-grant-confirm = سماح
senju-grant-move = نقل من { $session }
senju-not-granted = تعذّر السماح بذلك.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
# How it stands, beside common-offline and common-connected.
senju-stopped = متوقف
senju-needs-human = يتطلب تدخلك على الجهاز
senju-stopped-note = مفتاح الإيقاف مفعّل. تُرفض كل استدعاءات أدوات الشاشة، وأُلغيت الأذونات الممنوحة.
# { $session } is drawn brighter.
senju-operator = الجلسة المتحكّمة: { $session }
senju-policy-heading = ما يُسمح به للجلسات
senju-policy-off = عدم السماح
senju-policy-off-note = لا يمكن لأي جلسة استخدامه، ولا تطلب أي جلسة ذلك
senju-policy-ask = السؤال دائمًا
senju-policy-ask-note = يُطلب الإذن في كل جلسة، للعرض وللتحكّم
senju-policy-view = السماح بالعرض
senju-policy-view-note = يُسمح بالعرض دون سؤال، ويُطلب الإذن للتحكّم
senju-policy-operate = السماح بالتحكّم
senju-policy-operate-note = يُسمح بالعرض وبالتحكّم دون سؤال
