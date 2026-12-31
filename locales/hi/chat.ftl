# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = नई चैट
chat-today = आज
chat-yesterday = कल
chat-earlier = इससे पहले
chat-none = अभी कोई चैट नहीं है।
chat-problem-of = { $name }: { $problem }

## In place of a chat

chat-unavailable = Just Chat की बिल्ट-इन स्क्रीन उपलब्ध नहीं है।
chat-connecting = Gasho सर्वर से कनेक्ट होने का इंतज़ार है…
chat-missing = यह चैट नहीं मिली। इसे मिटा दिया गया है या इसका वर्किंग सर्वर ऑफ़लाइन है।

## The first screen of a new chat

chat-start-with = { $agent } से चैट करें
chat-starting = शुरू हो रहा है…
chat-runs-on = { $server } पर चलती है ·{ " " }
chat-change-server = सेटिंग में बदलें

## The chat open

chat-saving-name = सेव हो रहा है…
chat-rename-tip = नाम बदलें
chat-delete-ends = इससे सेशन भी खत्म हो जाएगा।
chat-offline = { $server } ऑफ़लाइन है। कनेक्ट होने पर बातचीत वहीं से आगे बढ़ाई जा सकती है।
chat-not-started = इस चैट का सेशन अभी शुरू नहीं हुआ है।
chat-start = शुरू करें
chat-not-reopened = इस चैट की बातचीत फिर से नहीं खोली जा सकी।
chat-open-again = फिर से कोशिश करें
chat-start-another = नई चैट शुरू करें
chat-waiting-session = सेशन का इंतज़ार है…
chat-reopening = बातचीत फिर से खुल रही है…
chat-keep-session = सेशन को सूची में सेव करें

## Why no chat can be started

chat-server-outdated = { $server } का gasho-daemon चैट शुरू नहीं कर सकता। gasho-daemon अपडेट करें।
chat-server-part-stopped = { $server } पर Just Chat नहीं चल रहा है।
chat-open-plugins = “प्लगइन” स्क्रीन खोलें
chat-server-cannot = इस वर्किंग सर्वर पर चैट शुरू नहीं की जा सकती।
chat-no-server = कोई भी वर्किंग सर्वर चैट शुरू नहीं कर सकता। ऐसे gasho-daemon पर अपडेट करें जिसमें चैट की सुविधा हो।
chat-daemon-cannot = यह gasho-daemon चैट शुरू नहीं कर सकता।
chat-part-stopped = Just Chat का daemon वाला हिस्सा नहीं चल रहा है।
chat-agent-outdated = इस वर्किंग सर्वर का gasho-daemon यह एजेंट शुरू नहीं कर सकता।
chat-agent-not-installed = यह इस वर्किंग सर्वर पर इंस्टॉल नहीं है।
chat-agent-logged-out = लॉग इन करना ज़रूरी है।
chat-agent-cannot = इसे इस वर्किंग सर्वर पर शुरू नहीं किया जा सकता।
chat-agent-no-chats = इस वर्किंग सर्वर के gasho-daemon में इस एजेंट से चैट करने की सुविधा नहीं है।

## What went wrong

chat-unknown-reason = वजह पता नहीं है।
chat-no-session-id = सेशन की ID नहीं मिली।
chat-session-missing = फिर से शुरू किया गया सेशन नहीं मिला।
chat-session-ended = चैट का सेशन खत्म हो गया है।
chat-session-not-ended = सेशन खत्म नहीं किया जा सका: { $error }
chat-session-not-kept = सेशन को चैट की सूची में सेव नहीं किया जा सका: { $error }
chat-launched-not-kept = सेशन शुरू हो गया, लेकिन उसे चैट की सूची में सेव नहीं किया जा सका: { $error }
chat-resumed-not-kept = बातचीत फिर से शुरू हो गई, लेकिन उसे चैट की सूची में सेव नहीं किया जा सका: { $error }
chat-setting-not-kept = सेव नहीं हो सका: { $why }
chat-value-not-saved = वैल्यू सेव नहीं हो सकी।
chat-answer-unread = Just Chat से मिला जवाब नहीं पढ़ा जा सका। { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = चैट बनाना
chat-log-attach = चैट का सेशन सेव करना
chat-log-rename = चैट का नाम बदलना
chat-log-delete = चैट मिटाना

## Just Chat's settings

chat-settings-server = वर्किंग सर्वर
chat-settings-server-note = नई चैट इस वर्किंग सर्वर पर शुरू होती हैं। मौजूदा चैट उसी वर्किंग सर्वर पर चलती रहती हैं जिस पर वे बनाई गई थीं।
chat-settings-offline = { $server } (ऑफ़लाइन)
