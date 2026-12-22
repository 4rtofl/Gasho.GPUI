# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = पूरा हुआ
turns-state-ask = सवाल
turns-state-wait = इंतज़ार
turns-state-working = काम जारी
turns-state-progress = प्रगति पर
turns-state-post = पोस्ट

## What the message box says while it is empty

turns-placeholder-reaction = लिखें कि इसे क्या करना है और कब
turns-placeholder-next = आगे का प्रॉम्प्ट भेजें
turns-placeholder-next-number = भेजने पर टर्न { $turn } शुरू होगा और सबसे नया टर्न खुलेगा
turns-placeholder-interrupt = काम के दौरान ही प्रॉम्प्ट भेजें
turns-placeholder-interrupt-number = भेजने पर यह टर्न { $turn } के काम में जुड़ेगा
turns-placeholder-after-work = इस काम के बाद भेजा जाने वाला प्रॉम्प्ट
turns-placeholder-after-work-number = भेजने पर इस काम के बाद टर्न { $turn } शुरू होगा

## The button to the latest turn, over the message box

turns-latest = सबसे नए पर वापस जाएँ (टर्न { $turn })
turns-latest-working = टर्न { $turn } पर काम जारी · देखें
turns-latest-waiting = टर्न { $turn } को आपका इंतज़ार है · देखें
turns-latest-ask = टर्न { $turn } में आपके लिए सवाल है · देखें
turns-latest-done = टर्न { $turn } पूरा हुआ · देखें

## The row of the turns, and what shows over one the pointer is on

turns-earlier = पहले के { $count }
turns-preview = टर्न { $turn } · { $from } → { $to }
turns-preview-state = टर्न { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = आप: { $prompt }

## The list of the turns

turns-list = सूची
turns-list-all = { $count } टर्न, सबसे नए पहले
turns-list-found = { $count } टर्न
turns-list-none = इससे मेल खाता कोई टर्न नहीं है
turns-list-gap = — { $from } से { $to } तक कुछ नहीं

## A turn's page

turns-heading = टर्न { $turn } · आप
turns-heading-at = टर्न { $turn } · आप · { $time }
turns-heading-post = टर्न { $turn } · { $name } चला · { $time }
turns-post-event = इवेंट: { $event }
turns-post-ran = { $name } चला
turns-answers-ask = टर्न { $turn } के सवाल का जवाब
turns-answered-by = आपका जवाब: “{ $prompt }” (टर्न { $turn })
turns-took = { $time } · { $minutes } मि॰
turns-added = जोड़ा गया
turns-added-at = जोड़ा गया · { $time } बजे मिला
turns-stop-hook = Stop hook की वजह से जारी रहा
turns-steps-hidden = नहीं दिखाए गए: { $said ->
    [one] बीच का { $said } मैसेज
   *[other] बीच के { $said } मैसेज
} और { $tools } टूल कॉल
turns-steps-show = इन्हें दिखाएँ
turns-steps-hide = छिपाएँ

## A turn just sent, or under way

turns-sent-sending = भेजा जा रहा है…
turns-sent-starting = काम शुरू हो रहा है…
turns-working-tool = काम जारी · टूल कॉल { $call }
turns-answer-comes = काम पूरा होने पर जवाब यहाँ दिखेगा।
turns-waiting = आपका इंतज़ार है
turns-waiting-tip = मैसेज बॉक्स में जवाब दें

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = { $what } की अनुमति दी
turns-answer-always = { $what } की हमेशा के लिए अनुमति दी
turns-answer-deny = { $what } को अस्वीकार किया
turns-answer-question = सवाल का जवाब दिया: { $what }
turns-answer-approve = योजना मंज़ूर की
turns-answer-revise = योजना में बदलाव माँगे: { $what }

## Skills

turns-skill = स्किल
turns-skill-started = { $skill } शुरू हुई
turns-skills-used = इस्तेमाल हुई स्किल
turns-skill-by-person = आपने टाइप की
turns-skill-by-claude = Claude ने इस्तेमाल की
turns-skill-args = आर्ग्युमेंट
turns-skill-tools = इसके चलने के दौरान { $count } टूल कॉल
turns-skill-using = { $skill } का इस्तेमाल हो रहा है
turns-skill-using-since = { $skill } का इस्तेमाल हो रहा है · { $time } से

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = जनरेट हो रहा है
turns-reply-complete = पूरा हुआ
turns-reply-error = गड़बड़ी
turns-reply-cancelled = बीच में रोका गया
turns-working-since = काम जारी · { $time } से
turns-reply-haiku = Haiku की लिखी हेडिंग
turns-reply-regenerate = फिर से जनरेट करें
turns-reply-not-regenerated = जवाब फिर से जनरेट नहीं हो सका: { $error }
turns-reply-not-sent = प्रॉम्प्ट नहीं भेजा जा सका।
turns-reply-maybe-sent = हो सकता है कि प्रॉम्प्ट न भेजा गया हो। अगर वह बातचीत में नहीं है, तो फिर से कोशिश करें।
turns-cvp = CVP ({ $tier })
turns-cvp-account = अकाउंट की सेटिंग में CVP चालू है
turns-cvp-on = CVP चालू है

## What the agent does while it works

turns-now = अभी
turns-awaiting-what = किसका इंतज़ार है
turns-awaiting-then = उसके बाद
turns-told = इसने क्या लिखा
turns-activity-empty = अभी तक कुछ नहीं किया
turns-activity-waiting = स्टैंडबाय पर
turns-activity-more = { $count } और चरण
turns-activity-less = कम दिखाएँ

## Its steps, and the tool calls in them

turns-steps = चरण
turns-steps-done = { $done ->
    [one] { $count } में से { $done } पूरा
   *[other] { $count } में से { $done } पूरे
}
turns-waiting-steps = चरण
turns-waiting-steps-at = चरण { $step } / { $steps }
turns-step-tools = { $count } टूल कॉल
turns-step-errors = { $count ->
    [one] { $count } गड़बड़ी
   *[other] { $count } गड़बड़ियाँ
}
turns-step-running = चल रहा है
turns-step-success = सफल
turns-step-error = गड़बड़ी
turns-step-stopped = रुक गया
turns-step-no-result = कोई नतीजा नहीं
turns-step-said = बीच का मैसेज
turns-step-args = आर्ग्युमेंट
turns-step-no-args = (कोई नहीं)

## What runs in the background

turns-background = बैकग्राउंड में चल रहा है
turns-background-still = अब भी चल रहा है
turns-task-monitor = मॉनिटर
turns-task-agent = सबएजेंट
turns-task-workflow = वर्कफ़्लो
turns-task-shell = शेल
turns-task-since = { $time } से
turns-task-stop = रोकें
turns-task-stopping = रोका जा रहा है…
turns-task-stop-tip = इसे Claude Code की टास्क सूची में रोका जाता है और Claude को इसकी जानकारी दी जाती है
