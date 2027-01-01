# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = डिफ़ॉल्ट ({ $model })
composer-model-default-note = Claude Code का डिफ़ॉल्ट (सुझाया गया) मॉडल
composer-model-opus-note = मुश्किल काम और रोज़ के काम, दोनों के लिए
composer-model-fable-note = सबसे मुश्किल समस्याओं के लिए
composer-model-sonnet-note = आसान कामों के लिए किफ़ायती
composer-model-haiku-note = छोटे सवालों के सबसे तेज़ जवाब
composer-model-now = मौजूदा मॉडल
composer-model-api-note = API कनेक्शन का मॉडल (बदला नहीं जा सकता)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = अन्य मॉडल
composer-switches-on-send = भेजने पर बदलेगा
composer-switches-on-send-simplify = भेजने पर बदलेगा (जवाब सरल करें: चालू)
composer-switches-on-send-to = भेजने पर { $names } पर स्विच होगा
composer-effort-low = तेज़ी को प्राथमिकता देता है
composer-effort-medium = सामान्य
composer-effort-high = ध्यान से सोचता है
composer-effort-xhigh = और भी ध्यान से सोचता है
composer-effort-max = सबसे ज़्यादा ध्यान से सोचता है
composer-effort-and-ultracode = Effort और Ultracode
composer-tools-heading = टूल
composer-tools-both = Ultracode और Fast
composer-tools-simplify = जवाब सरल करें
composer-tools-simplify-on = जवाब सरल करें (चालू)
composer-tools-goal = लक्ष्य
composer-tools-goal-about = अगला मैसेज लक्ष्य बनेगा

## The message box

composer-placeholder = एजेंट के लिए प्रॉम्प्ट लिखें…
composer-chat-placeholder = मैसेज लिखें…
composer-read-only = इस सेशन में Gasho से नहीं लिखा जा सकता
composer-shell = शेल
composer-shell-tip = “!” से शुरू होने वाला इनपुट, Claude Code के शेल मोड में सीधे शेल कमांड के रूप में चलता है
composer-send = भेजें
composer-send-run = चलाएँ
composer-send-schedule = शेड्यूल करें
composer-send-stop = रोकें (Esc)
composer-session-starting = सेशन शुरू होने का इंतज़ार है…
composer-session-ended = यह सेशन खत्म हो गया है

## The line under the message box

composer-hint-send = { $keys } से भेजें
composer-hint-run = { $keys } से शेल कमांड चलाएँ
composer-hint-break = { $keys } से नई लाइन
composer-hint-not-started-here = यह सेशन Gasho से शुरू नहीं हुआ था, इसलिए इसमें कुछ नहीं भेजा जा सकता
composer-too-long = आपका मैसेज बहुत लंबा है। इसे ज़्यादा से ज़्यादा 20,000 कैरेक्टर का रखें।
composer-waiting-to-send = { $count ->
    [one] { $count } मैसेज कतार में है। काम पूरा होने पर इसे भेजा जाएगा।
   *[other] { $count } मैसेज कतार में हैं। काम पूरा होने पर इन्हें क्रम से भेजा जाएगा।
}
composer-waiting-elsewhere = इसका जवाब Gasho से नहीं दिया जा सकता। टर्मिनल या आधिकारिक ऐप में जवाब दें।
composer-unsent = कनेक्शन टूट गया, इसलिए हो सकता है कि आपका आखिरी प्रॉम्प्ट न पहुँचा हो।
composer-unsent-put-back = वापस मैसेज बॉक्स में डालें
composer-unsent-put-back-of = वापस मैसेज बॉक्स में डालें ({ $count } बाकी)
composer-session-no-model = इस सेशन में मॉडल नहीं बदला जा सकता।
composer-session-no-effort = इस सेशन में Effort नहीं बदला जा सकता।
composer-session-no-ultracode = इस सेशन में Ultracode इस्तेमाल नहीं किया जा सकता।
composer-session-no-fast = इस सेशन में Fast इस्तेमाल नहीं किया जा सकता।
composer-model-no-model = मौजूदा मॉडल को बदला नहीं जा सकता।
composer-model-no-effort = मौजूदा मॉडल का Effort नहीं बदला जा सकता।
composer-model-no-ultracode = मौजूदा मॉडल के साथ Ultracode इस्तेमाल नहीं किया जा सकता।
composer-model-no-fast = मौजूदा मॉडल के साथ Fast इस्तेमाल नहीं किया जा सकता।

## Attachments (src/attachment.rs)

composer-attach = फ़ाइलें अटैच करें
composer-plus-tip = फ़ाइलें अटैच करना और अन्य विकल्प
composer-drop = अटैच करने के लिए यहाँ छोड़ें
composer-attach-not-to-shell = शेल कमांड के साथ फ़ाइलें अटैच नहीं की जा सकतीं
composer-attach-shell = शेल कमांड के साथ फ़ाइलें अटैच नहीं की जा सकतीं।
composer-attach-shell-remove = शेल कमांड के साथ फ़ाइलें अटैच नहीं की जा सकतीं। अटैचमेंट हटाएँ।
composer-attach-too-many = { $count ->
    [one] सिर्फ़ { $count } फ़ाइल अटैच की जा सकती है
   *[other] ज़्यादा से ज़्यादा { $count } फ़ाइलें अटैच की जा सकती हैं
}
composer-attach-too-large = { $name } का साइज़ { $size } MB से ज़्यादा है
composer-attach-too-large-together = सभी अटैचमेंट मिलाकर { $size } MB तक के हो सकते हैं
composer-attach-too-large-to-send = सभी अटैचमेंट मिलाकर { $size } MB तक के हो सकते हैं।
composer-attach-unreadable = { $name } को पढ़ा नहीं जा सका: { $error }
composer-attach-folder = { $name } को अटैच नहीं किया जा सकता, क्योंकि यह फ़ोल्डर है
composer-attach-not-a-file = { $name } को अटैच नहीं किया जा सकता, क्योंकि यह सामान्य फ़ाइल नहीं है
composer-attach-problems = { $first } (और { $count } अन्य)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } प्रॉम्प्ट भेजा गया
   *[other] { $count } प्रॉम्प्ट भेजे गए
}
composer-waiting-cancel = रद्द करें
composer-waiting-sending = भेजा जा रहा है…
composer-waiting-until-done = काम पूरा होने पर भेजा जाएगा
composer-waiting-until-done-turn = काम पूरा होने पर भेजा जाएगा · टर्न { $turn } बनेगा
composer-waiting-for-step = मौजूदा चरण के बाद पहुँचेगा · रद्द नहीं किया जा सकता
composer-waiting-until-step = मौजूदा चरण के बाद पहुँचेगा
composer-waiting-for-answer = अनुरोध का जवाब देने पर पहुँचेगा
composer-waiting-to-join = इससे पहले वाले प्रॉम्प्ट के काम में जुड़ेगा

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = मैसेज शेड्यूल करें
composer-schedule-at = { $date }, { $hour }:{ $minute } बजे
composer-schedule-sending = { $time } भेजा जाएगा ({ $left })
composer-schedule-soon = बस कुछ ही देर में
composer-schedule-in-minutes = { $count } मि॰ में
composer-schedule-in-hours = { $count } घं॰ में
composer-schedule-in-hours-minutes = { $hours } घं॰ { $minutes } मि॰ में
composer-schedule-in-days = { $count } दिन में
composer-schedule-in-days-hours = { $days } दिन { $hours } घं॰ में
composer-schedule-sends-note = { $sending }, यह स्क्रीन बंद होने पर भी।
composer-schedule-failed = { $time } का मैसेज नहीं भेजा जा सका
composer-schedule-change = बदलें
composer-schedule-cancel = रद्द करें
composer-schedule-dismiss = हटाएँ
composer-schedule-no-files = अटैचमेंट वाला मैसेज शेड्यूल नहीं किया जा सकता। अटैचमेंट हटाएँ या मैसेज शेड्यूल न करें।
composer-schedule-no-goal = लक्ष्य शेड्यूल नहीं किया जा सकता। लक्ष्य बंद करें या मैसेज शेड्यूल न करें।
composer-schedule-past = भेजने का समय निकल चुका है। कोई और समय चुनें।
composer-schedule-not-kept = शेड्यूल नहीं हो सका।
composer-schedule-not-canceled = रद्द नहीं किया जा सका।
composer-schedule-heading = मैसेज शेड्यूल करें
composer-schedule-edit-heading = भेजने का समय बदलें
composer-schedule-time = समय
composer-schedule-pick-later = बीता हुआ समय नहीं चुना जा सकता।
composer-schedule-confirm = पुष्टि करें
composer-schedule-not-changed = समय नहीं बदला जा सका।

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = टर्न { $turn } · { $heading }
composer-next-if-stopped = जवाब दिए बिना रोकने पर, आपका भेजा पहला प्रॉम्प्ट अगला होगा
composer-next-if-denied = अस्वीकार करने पर, आपका भेजा पहला प्रॉम्प्ट अगला होगा

## A permission request

composer-permission-heading = अनुमति का अनुरोध
composer-permission-input = इनपुट
composer-permission-allow = अनुमति दें
composer-permission-always = हमेशा अनुमति दें ({ $what })
composer-permission-always-tip = आगे से बिना पूछे अनुमति दी जाएगी: { $what }
composer-permission-deny = अस्वीकार करें
composer-permission-deny-claude = Claude काम रोककर आपके अगले प्रॉम्प्ट का इंतज़ार करेगा
composer-permission-deny-agent = { $agent } को बताया जाएगा कि आपने अस्वीकार किया है और { $agent } उसके मुताबिक जवाब देगा
composer-permission-old-daemon = Gasho से जवाब नहीं दिया जा सकता, क्योंकि इस वर्किंग सर्वर का gasho-daemon पुराना है। टर्मिनल या आधिकारिक ऐप में जवाब दें।

## A question

composer-question-from = { $agent } का सवाल
composer-question-many = जितने चाहें उतने चुनें
composer-question-as-message = इस सवाल का जवाब सीधे Gasho से नहीं दिया जा सकता। आपके जवाब देने पर, टर्मिनल का सवाल बंद हो जाता है और आपका जवाब अगले मैसेज के रूप में Claude को भेजा जाता है।
composer-question-answered = { $total } में से { $answered } के जवाब दिए
composer-question-sent = भेज दिया गया
composer-question-answer = जवाब दें
composer-question-answer-all = सभी सवालों के जवाब दें
composer-question-stop = जवाब दिए बिना रोकें
composer-question-stop-claude = जवाब दिए बिना Claude का काम रुक जाएगा। Claude आपके अगले प्रॉम्प्ट का इंतज़ार करेगा।
composer-question-stop-agent = बिना जवाब के { $agent } पर वापस जाता है
composer-question-bubble = ✋ सवाल

## A question to answer in the terminal

composer-terminal-badge = टर्मिनल में जवाब दें
composer-terminal-expired = सवाल का समय खत्म हो गया, इसलिए अब Gasho से इसका जवाब नहीं दिया जा सकता। टर्मिनल में जवाब दें।
composer-terminal-undelivered = यह सवाल Gasho तक नहीं पहुँचा, इसलिए यहाँ से इसका जवाब नहीं दिया जा सकता। टर्मिनल में जवाब दें।
composer-terminal-unanswerable = अब Gasho से इस सवाल का जवाब नहीं दिया जा सकता। टर्मिनल में जवाब दें।
composer-terminal-attach = इस सेशन का टर्मिनल खोलने के लिए वर्किंग सर्वर पर यह कमांड चलाएँ (बाहर निकलने के लिए Ctrl+])।
composer-terminal-list = सेशन के टर्मिनल की सूची देखने के लिए वर्किंग सर्वर पर यह कमांड चलाएँ।
composer-terminal-pick = सूची में इस सेशन के फ़ोल्डर ({ $folder }) का नाम ढूँढें और उसे { $command } से खोलें (बाहर निकलने के लिए Ctrl+])।
composer-terminal-pick-command = gasho-daemon attach <नाम>
composer-open-official-app = आधिकारिक ऐप में खोलें

## A plan to approve

composer-plan-heading = योजना की मंज़ूरी
composer-plan-question = { $agent } ने योजना बनाई है। इस पर आगे बढ़ें?
composer-plan-auto = हाँ, auto मोड में
composer-plan-edits = हाँ, लेकिन हर एडिट मुझसे मंज़ूर कराएँ
composer-plan-edits-tip = हर बार फ़ाइल एडिट करने से पहले अनुमति माँगी जाएगी
composer-plan-revise = बताएँ कि क्या बदलना है
composer-plan-send = भेजें
composer-plan-stop = रोकें
composer-plan-stop-tip = योजना मंज़ूर किए बिना Claude का काम रुक जाएगा। Claude आपके अगले प्रॉम्प्ट का इंतज़ार करेगा।

## The work running in the background

composer-background-heading = बैकग्राउंड में चल रहा है
composer-background-show = दिखाएँ कि बैकग्राउंड में क्या चल रहा है
composer-background-hide = बैकग्राउंड में जो चल रहा है, उसे छिपाएँ
composer-background-stop = रोकें
composer-background-stop-tip = इसे Claude Code की टास्क सूची में रोका जाता है और Claude को इसकी जानकारी दी जाती है।
composer-background-stop-all = सभी रोकें
composer-background-stop-all-tip = बैकग्राउंड में चल रही हर चीज़ को रोकता है
composer-background-stopping = रोका जा रहा है…

## A paused session coming back

composer-resuming = { $agent } फिर से शुरू हो रहा है।
composer-not-resumed = फिर से शुरू नहीं हो सका: { $error }
composer-resume-again = फिर से कोशिश करें
