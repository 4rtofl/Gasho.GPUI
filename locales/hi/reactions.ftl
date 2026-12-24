# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = ऑटोमेशन
reactions-automations-list = सभी ऑटोमेशन
reactions-automations-none = कोई ऑटोमेशन नहीं है। इसे बनाने के लिए किसी सेशन में कहें, जैसे “PR का रिव्यू होने पर /auto-review-triage चलाएँ।”
reactions-with-chrome = Chrome के साथ
reactions-with-chrome-tip = इसके शुरू किए सेशन में Claude in Chrome भी होता है
reactions-draft = ड्राफ़्ट (यह क्या करेगा और कब, यह अभी तय नहीं है)
reactions-conditions = शर्तें: { $conditions }
reactions-folder-undecided = अभी तय नहीं है
reactions-prompt = प्रॉम्प्ट
reactions-working-server = वर्किंग सर्वर
reactions-last-run = पिछली बार
reactions-never-ran = कभी नहीं

## The list of the Reactions

reactions-new = नया Reaction
reactions-group-draft = ड्राफ़्ट
reactions-group-enabled = चालू
reactions-group-paused = पॉज़
reactions-enabled = चालू
reactions-paused = पॉज़
reactions-none-yet = अभी कोई Reaction नहीं है
reactions-none-yet-how = बनाने के लिए इमोजी और नाम चुनें, फिर इसकी बातचीत में तय करें कि यह क्या करेगा और कब।
reactions-older-daemon = { $names } पर gasho-daemon पुराना है, इसलिए वहाँ के ऑटोमेशन यहाँ नहीं दिखते। उन्हें Reactions के रूप में देखने के लिए gasho-daemon अपडेट करें।

## A Reaction and its conversation

reactions-not-found = यह Reaction नहीं मिला। इसे मिटा दिया गया है या इसका वर्किंग सर्वर ऑफ़लाइन है।
reactions-chat-preparing = बातचीत तैयार हो रही है…
reactions-chat-failed = बातचीत तैयार नहीं हो सकी।
reactions-offline = { $server } ऑफ़लाइन है। कनेक्ट होने पर बातचीत वहीं से आगे बढ़ाई जा सकती है।
reactions-intro-draft = इस बातचीत में तय करें कि यह क्या करेगा और कब। जैसे, लिखें: “4rtofl/Gasho.Epic के किसी PR पर रिव्यू में बदलाव माँगे जाने पर, उसके worktree में /auto-review-triage चलाएँ।”
reactions-intro = इस बातचीत में आप इसका इवेंट, शर्तें और प्रॉम्प्ट बदल सकते हैं या इसे पॉज़ कर सकते हैं। हर बार चलने पर इसने क्या किया, यह यहाँ पोस्ट होता है।
reactions-pause = पॉज़ करें
reactions-resume = फिर से शुरू करें
reactions-resume-undecided = यह क्या करेगा और कब, यह तय होने पर ही इसे चालू किया जा सकता है
reactions-run-now = अभी चलाएँ
reactions-run-undecided = यह क्या करेगा और कब, यह तय होने पर ही इसे चलाया जा सकता है
reactions-run-needs-pr = यह Reaction PR की ब्रांच के worktree में चलता है, इसलिए PR के बिना इसे अभी नहीं चलाया जा सकता
reactions-run-needs-session = यह Reaction रुके हुए सेशन के फ़ोल्डर में चलता है, इसलिए रुके हुए सेशन के बिना इसे अभी नहीं चलाया जा सकता
reactions-edit = नाम और इमोजी बदलें
reactions-delete-note = इसकी बातचीत भी मिट जाएगी।

## Its dialog

reactions-new-note = साइडबार और सूची में दिखने वाला इमोजी और नाम चुनें। यह क्या करेगा और कब, यह बनाने के बाद इसकी बातचीत में तय होता है।
reactions-edit-note = साइडबार और सूची में दिखने वाला इमोजी और नाम बदलें।
reactions-emoji = आइकॉन का इमोजी
reactions-no-emoji = कोई इमोजी नहीं (नाम के पहले अक्षर)
reactions-create = बनाएँ
reactions-creating = बनाया जा रहा है…
reactions-name-empty = नाम डालें।
reactions-name-long = नाम ज़्यादा से ज़्यादा { $max } कैरेक्टर का हो सकता है।
reactions-name-taken = इस वर्किंग सर्वर पर इस नाम का Reaction पहले से है।
reactions-not-created = बनाया नहीं जा सका।
reactions-not-run = चलाया नहीं जा सका।

## What starts it (src/automation.rs)

reactions-when-review = जब { $repo } के किसी PR का रिव्यू हो
reactions-when-checks = जब { $repo } के किसी PR पर CI पूरा हो
reactions-when-comment-issue = जब { $repo } के किसी इश्यू पर कमेंट आए
reactions-when-comment-pr = जब { $repo } के किसी PR पर कमेंट आए
reactions-when-comment = जब { $repo } के किसी इश्यू या PR पर कमेंट आए
reactions-when-review-request = जब { $repo } के किसी PR पर रिव्यू का अनुरोध आए
reactions-when-days = हर { $days } को { $time } बजे
reactions-when-every-day = हर दिन { $time } बजे
reactions-when-stopped-question = जब कोई सेशन सवाल पूछकर रुके
reactions-when-stopped-ended = जब कोई सेशन अपना टर्न पूरा करे
reactions-when-stopped-either = जब कोई सेशन सवाल पूछकर रुके या अपना टर्न पूरा करे
reactions-when-stopped = जब कोई सेशन रुके
reactions-when-unknown = ऐसा ट्रिगर जिसे Gasho का यह वर्शन नहीं पढ़ सकता
reactions-side-by-side = { $before }, { $next }
reactions-worktree-of-pr = PR की ब्रांच का worktree
reactions-folder-of-stopped = रुके हुए सेशन का फ़ोल्डर

## The conditions on it, listed after reactions-conditions

reactions-if-reviewed-by = { $author } का रिव्यू
reactions-if-approved = मंज़ूर किया गया
reactions-if-changes-requested = बदलाव माँगे गए
reactions-if-commented = कमेंट किया गया
reactions-if-verdict = रिव्यू का फ़ैसला { $state }
reactions-if-body = टेक्स्ट में “{ $body }” हो
reactions-if-success = चेक पास हुए
reactions-if-failure = चेक फ़ेल हुए
reactions-if-result = नतीजा { $state }
reactions-if-comment-by = { $author } का कमेंट
reactions-requested-of = { $reviewer } से अनुरोध
reactions-requested-of-me = आपसे अनुरोध
reactions-pr-of = { $author } का PR
reactions-if-session-in = { $folder } में मौजूद सेशन
reactions-if-question = सवाल में “{ $body }” हो
reactions-if-last-reply = आखिरी जवाब में “{ $body }” हो
reactions-if-question-or-reply = सवाल या आखिरी जवाब में “{ $body }” हो

## The event that ran it

reactions-event-review = रिव्यू
reactions-event-checks = CI पूरा हुआ
reactions-event-comment = कमेंट
reactions-event-review-request = रिव्यू का अनुरोध
reactions-event-question = सेशन का सवाल
reactions-event-turn-ended = टर्न पूरा हुआ
reactions-event-stopped = सेशन रुका
reactions-event-schedule = शेड्यूल: { $time }
reactions-event-manual = मैन्युअल रूप से चलाया गया
reactions-event = { $kind }: { $what }
reactions-event-detail = { $event } ({ $detail })
reactions-verdict-approved = मंज़ूर किया गया
reactions-verdict-changes-requested = बदलाव माँगे गए
reactions-verdict-commented = कमेंट किया गया
reactions-result-success = पास हुआ
reactions-result-failure = फ़ेल हुआ

## What came of a run

reactions-skipped-no-worktree = छोड़ा गया, क्योंकि कोई worktree नहीं है
reactions-skipped-daily-limit = छोड़ा गया, क्योंकि दिन की सीमा पूरी हो गई
reactions-not-started = शुरू नहीं हो सका
reactions-running = चल रहा है
reactions-no-reply = जवाब में कोई टेक्स्ट नहीं
reactions-open-session = सेशन खोलें
reactions-session-ended = सेशन खत्म हो चुका है

## The records of the runs

reactions-history = इतिहास
reactions-history-note = Reactions ने हर बार चलने पर क्या किया
reactions-filter-automations = नाम या इवेंट से ऑटोमेशन फ़िल्टर करें
reactions-filter = नाम या इवेंट से Reactions फ़िल्टर करें
reactions-runs = { $count } रिकॉर्ड
reactions-no-runs = अभी कोई रिकॉर्ड नहीं है।
reactions-runs-shown = { $total } में से { $shown } दिखाए जा रहे हैं
reactions-runs-more = { $count } और दिखाएँ
reactions-column-time = समय
reactions-column-automation = ऑटोमेशन
reactions-column-event = इवेंट
reactions-column-result = नतीजा
reactions-sort-none = क्रम: डिफ़ॉल्ट
reactions-sort-time = क्रम: समय
reactions-sort-automation = क्रम: ऑटोमेशन
reactions-sort-reaction = क्रम: Reaction
reactions-name-deleted = { $name } (मिटाया गया)
reactions-history-not-loaded = इतिहास लोड नहीं हो सका।
reactions-history-failed = { $server }: { $why }

## A post in its conversation

reactions-post-event = इवेंट:{ " " }
reactions-post-skipped = छोड़ा गया
reactions-post-done = पूरा हुआ
reactions-post-working = काम चल रहा है…
reactions-post-no-reply = जवाब में कोई टेक्स्ट नहीं है।
