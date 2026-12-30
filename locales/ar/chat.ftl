# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = دردشة جديدة
chat-today = اليوم
chat-yesterday = أمس
chat-earlier = قبل ذلك
chat-none = لا توجد دردشات بعد.
# { $name }: a working server or an agent. { $problem }: a sentence.
chat-problem-of = { "\u200F" }{ $name }: { $problem }

## In place of a chat

chat-unavailable = شاشة Just Chat المدمجة غير متاحة.
chat-connecting = بانتظار الاتصال بخادم Gasho…
chat-missing = لم يُعثر على هذه الدردشة. إما أنها حُذفت، أو أن خادم العمل الخاص بها غير متصل.

## The first screen of a new chat

# { $agent }: such as Claude or GPT.
chat-start-with = بدء دردشة مع { $agent }
chat-starting = جارٍ البدء…
# { $server }: a working server's name. A link follows on the line: chat-change-server.
chat-runs-on = تعمل على { $server } ·{ " " }
chat-change-server = تغيير من الإعدادات

## The chat open

chat-saving-name = جارٍ الحفظ…
chat-rename-tip = إعادة التسمية
chat-delete-ends = سيؤدي ذلك إلى إنهاء الجلسة أيضًا.
# { $server }: a working server's name.
chat-offline = { $server } غير متصل. يمكنك المتابعة من حيث توقفت بعد عودة الاتصال.
chat-not-started = لم تبدأ جلسة هذه الدردشة بعد.
chat-start = بدء
chat-not-reopened = تعذّرت إعادة فتح محادثة هذه الدردشة.
chat-open-again = إعادة المحاولة
chat-start-another = بدء دردشة جديدة
chat-waiting-session = بانتظار الجلسة…
chat-reopening = جارٍ إعادة فتح المحادثة…
# Tries again to keep the session with its chat in the list.
chat-keep-session = حفظ الجلسة في القائمة

## Why no chat can be started

# { $server }: a working server's name.
chat-server-outdated = لا يستطيع gasho-daemon على { $server } بدء الدردشات. حدّث gasho-daemon.
chat-server-part-stopped = لا يعمل Just Chat على { $server }.
# The button beside it, in the band over the page.
chat-open-plugins = فتح المكوّنات الإضافية
chat-server-cannot = لا يمكن بدء الدردشات على خادم العمل هذا.
chat-no-server = لا يوجد خادم عمل يمكنه بدء دردشة. حدّث إلى إصدار من gasho-daemon يدعم الدردشات.
chat-daemon-cannot = لا يستطيع gasho-daemon هذا بدء الدردشات.
chat-part-stopped = الجزء الخاص بـ Just Chat في الـ daemon لا يعمل.
# After an agent's name (chat-problem-of).
chat-agent-outdated = لا يستطيع gasho-daemon على خادم العمل هذا بدء هذا الوكيل.
chat-agent-not-installed = غير مثبّت على خادم العمل هذا.
chat-agent-logged-out = يلزم تسجيل الدخول.
chat-agent-cannot = لا يمكن بدؤه على خادم العمل هذا.
chat-agent-no-chats = لا يدعم gasho-daemon على خادم العمل هذا الدردشة مع هذا الوكيل.

## What went wrong

chat-unknown-reason = السبب غير معروف.
chat-no-session-id = لم يصل معرّف الجلسة.
chat-session-missing = لم يُعثر على الجلسة المستأنفة.
chat-session-ended = انتهت جلسة الدردشة.
chat-session-not-ended = تعذّر إنهاء الجلسة: { $error }
chat-session-not-kept = تعذّر حفظ الجلسة في قائمة الدردشات: { $error }
chat-launched-not-kept = بدأت الجلسة، لكن تعذّر حفظها في قائمة الدردشات: { $error }
chat-resumed-not-kept = استؤنفت المحادثة، لكن تعذّر حفظها في قائمة الدردشات: { $error }
# A setting of Just Chat. { $why } may be chat-value-not-saved.
chat-setting-not-kept = تعذّر الحفظ: { $why }
chat-value-not-saved = تعذّر حفظ القيمة.
chat-answer-unread = تعذّرت قراءة استجابة Just Chat. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = إنشاء دردشة
chat-log-attach = حفظ جلسة دردشة
chat-log-rename = إعادة تسمية دردشة
chat-log-delete = حذف دردشة

## Just Chat's settings

chat-settings-server = خادم العمل
chat-settings-server-note = تبدأ الدردشات الجديدة على خادم العمل هذا. وتستمر الدردشات الموجودة في العمل على خادم العمل الذي أُنشئت عليه.
# { $server }: a working server's name.
chat-settings-offline = { $server } (غير متصل)
