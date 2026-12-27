# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 घंटे
usage-week = हफ़्ता
usage-model-week = { $model } हफ़्ता
usage-limit = सीमा
usage-span-minutes = { $count } मिनट
usage-span-hours = { $count ->
    [one] { $count } घंटा
   *[other] { $count } घंटे
}
usage-span-days = { $count } दिन

## The limits' names where there is room

usage-five-hour-limit = 5 घंटे की सीमा
usage-week-limit = साप्ताहिक सीमा
usage-week-limit-all = साप्ताहिक सीमा (सभी मॉडल)
usage-week-limit-of = साप्ताहिक सीमा ({ $name })
usage-five-hour-limit-of = 5 घंटे की सीमा ({ $name })
usage-plan-limit = इस्तेमाल की सीमा
usage-span-limit = सीमा ({ $span })
usage-span-limit-of = सीमा ({ $span }, { $name })

## When a limit starts again

usage-reset-done = रीसेट हो गई
usage-reset-at = { $time } बजे रीसेट होगी
usage-reset-on = { $weekday }, { $date } को { $time } बजे रीसेट होगी
usage-reset-in = { $time } बाकी
usage-reset-until = { $time } तक
usage-week-day = अभी: 7 में से दिन { $day }

## The footer

usage-reconnecting = फिर से कनेक्ट हो रहा है…
usage-connected-tip = Gasho सर्वर से कनेक्ट है
usage-reconnecting-tip = Gasho सर्वर से फिर से कनेक्ट हो रहा है
usage-context = कॉन्टेक्स्ट
usage-machine-memory = { $machine } मेमोरी
usage-memory-unsupported = सपोर्ट नहीं है

## The details the footer opens on

usage-memory-of = { $machine } की मेमोरी
usage-context-tokens = { $used } / { $size } टोकन
usage-from-reply = आखिरी जवाब के मुताबिक ({ $when })
usage-from-claude = Claude.ai से पढ़ा गया ({ $when })
usage-from-agy = agy usage से पढ़ा गया ({ $when })
usage-from-codex = Codex से मिला ({ $when })
usage-from-codex-plan = Codex से मिला, { $plan } प्लान ({ $when })
usage-offline = वर्किंग सर्वर ऑफ़लाइन है। आखिरी बार मिली वैल्यू दिखाई जा रही हैं।
usage-reading = इस्तेमाल की सीमाएँ पढ़ी जा रही हैं…
usage-reading-models = हर मॉडल की साप्ताहिक सीमा पढ़ी जा रही है…
usage-none-yet = Claude.ai प्लान में, इस्तेमाल की सीमाएँ पहले जवाब के बाद दिखती हैं।
usage-no-plan = इस वर्किंग सर्वर पर Claude Code किसी Claude.ai प्लान से नहीं चल रहा है, इसलिए इस्तेमाल की कोई सीमा नहीं है।
usage-models-by-login = इस वर्किंग सर्वर के Claude Code लॉगिन से हर मॉडल की साप्ताहिक सीमा नहीं पढ़ी जा सकती।
usage-models-outdated = इस वर्किंग सर्वर का gasho-daemon पुराना है, इसलिए हर मॉडल की साप्ताहिक सीमा नहीं पढ़ी जा सकती।
usage-models-not-shown = { $problem } हर मॉडल की साप्ताहिक सीमा नहीं दिखाई जा सकती।
usage-read-again = फिर से पढ़ें

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = { $since } से डेटाबेस (hub.db) में लिखा नहीं जा पा रहा है (पिछली नाकाम कोशिश: { $last })। स्क्रीन अपडेट होती रहती हैं और आप काम जारी रख सकते हैं, लेकिन इस दौरान के इवेंट, नोटिफ़िकेशन और कार्रवाइयाँ रिकॉर्ड नहीं होतीं। देखें कि Gasho सर्वर की मशीन पर डिस्क में कितनी जगह खाली है और hub.db में लिखा जा सकता है या नहीं। { $error }
