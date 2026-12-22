# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } का काम पूरा हुआ
app-notification-error = { $session } गड़बड़ी की वजह से रुक गया
app-notification-question = { $session } का आपसे एक सवाल है
app-notification-plan = { $session } को योजना पर आपकी मंज़ूरी का इंतज़ार है
app-notification-permission = { $session } को आपकी अनुमति का इंतज़ार है
app-notification-idle = { $session } इनपुट के लिए तैयार है
app-notification-open = खोलें

## Before the connection (src/ui/auth.rs)

app-connecting = gasho-hub से कनेक्ट हो रहा है…
app-connect-failed = gasho-hub से कनेक्ट नहीं हो पा रहा है
app-connect-failed-note = सर्वर का URL जाँचें, फिर दोबारा कनेक्ट करें।
app-server-url = सर्वर का URL
app-reconnect = फिर से कनेक्ट करें
app-register-again = फिर से रजिस्टर करें
app-register-title = इस डिवाइस को रजिस्टर करें
app-register-note = Gasho इस्तेमाल करने के लिए, रजिस्ट्रेशन कोड से इस डिवाइस को रजिस्टर करें।
app-registration-code = रजिस्ट्रेशन कोड
app-device-name = इस डिवाइस का नाम
app-code-how = रजिस्ट्रेशन कोड इनमें से किसी भी तरीके से पाएँ। कोड 10 मिनट तक मान्य रहता है और सिर्फ़ एक बार इस्तेमाल हो सकता है।
app-code-by-command = Gasho सर्वर पर { $command } चलाएँ
app-code-by-device = किसी रजिस्टर किए गए डिवाइस पर Gasho की “डिवाइस” स्क्रीन खोलें
app-connects-to = सर्वर: { $url }
app-change-server = बदलें

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho सर्वर (gasho-hub) इस ऐप से पुराना है, इसलिए कुछ चीज़ें ठीक से काम नहीं करेंगी। “डिवाइस” स्क्रीन पर Gasho सर्वर अपडेट करें।
app-outdated = GPUI ऐप (gasho-gpui) Gasho सर्वर से पुराना है, इसलिए कुछ चीज़ें ठीक से काम नहीं करेंगी। GPUI ऐप अपडेट करें।
app-open-devices = “डिवाइस” स्क्रीन खोलें
app-open-releases = GPUI ऐप की रिलीज़ खोलें

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = होम
app-worktree-not-listed = यह worktree साइडबार में नहीं है।
app-worktree-empty = इस worktree में कोई सेशन नहीं है। टैब के दाईं ओर + से नया सेशन शुरू करें या बाईं ओर इतिहास से कोई पिछली बातचीत फिर से खोलें।
app-worktree-of-registered = यह आपकी जोड़ी गई रिपॉज़िटरी का worktree है, इसलिए जब तक यह Git की सूची में है, साइडबार में दिखता रहेगा।
app-worktree-of-registered-named = यह आपकी जोड़ी गई रिपॉज़िटरी ({ $repo }) का worktree है, इसलिए जब तक यह Git की सूची में है, साइडबार में दिखता रहेगा।
app-worktree-forget = साइडबार से हटाएँ
app-session-starting = सेशन शुरू हो रहा है। यह जल्द ही दिखेगा।
app-session-not-gasho = यह सेशन नहीं दिखाया गया है, क्योंकि इसे Gasho से शुरू नहीं किया गया था।
app-session-missing = यह सेशन नहीं मिला। यह खत्म हो गया है या इस वर्किंग सर्वर का gasho-daemon कनेक्ट नहीं है।
app-session-missing-on = यह सेशन नहीं मिला। यह खत्म हो गया है या { $server } का gasho-daemon कनेक्ट नहीं है।

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = worktree, सेशन और कार्रवाइयाँ खोजें
app-palette-none = “{ $query }” से मेल खाता कुछ नहीं मिला
app-palette-move = ऊपर-नीचे जाएँ
app-palette-run = चलाएँ
app-palette-toggle = खोलें या बंद करें
app-palette-actions = कार्रवाइयाँ
app-palette-pages = पेज
app-palette-worktrees = Worktree
app-palette-sessions = सेशन
app-palette-open-sidebar = साइडबार खोलें
app-palette-fold-sidebar = साइडबार समेटें
app-palette-next = अगले worktree पर जाएँ
app-palette-no-next = यह साइडबार का आखिरी worktree है।
app-palette-previous = पिछले worktree पर जाएँ
app-palette-no-previous = यह साइडबार का पहला worktree है।
app-palette-delete-session = खुला सेशन मिटाएँ…
app-palette-no-session = कोई सेशन खुला होने पर उपलब्ध।
app-palette-new-session = नया सेशन…
app-palette-repos = रिपॉज़िटरी जोड़ें या हटाएँ…
app-palette-clone = रिपॉज़िटरी क्लोन करें…
app-palette-settings = सेटिंग
app-palette-accounts = अकाउंट
app-palette-branch = ब्रांच { $branch }
app-palette-folder = फ़ोल्डर { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = नया नाम
app-new-heading-name = नई हेडिंग का नाम
app-heading-name = हेडिंग का नाम
app-filter-conversations = प्रॉम्प्ट या पहली लाइन से फ़िल्टर करें
app-search-settings = सेटिंग खोजें
app-login-code = कोड
app-api-name = जैसे: कंपनी का इन्फ़रेंस सर्वर
app-reaction-name = जैसे: epic-review
app-folder-name = जैसे: my-workspace
app-clone-repo = owner/name या GitHub का URL
app-clone-folder = खाली छोड़ने पर रिपॉज़िटरी का नाम
app-other-answer = अन्य (अपने शब्दों में जवाब दें)
app-plan-feedback = बताएँ कि क्या बदलना है। Claude फिर से योजना बनाएगा
app-screen-feedback = { $agent } को वजह बताएँ या यह कि इसकी जगह क्या करना है (वैकल्पिक)

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = इसे इस्तेमाल करने के लिए, { $server } पर ~/.qwen/ में मॉडल और API कुंजी सेट करें।
app-agent-needs-login = इसे इस्तेमाल करने के लिए, { $server } पर { $command } चलाएँ।
app-agent-not-checked = { $server } पर { $agent } की स्थिति की जाँच नहीं हो पा रही है।
app-launch-tip = { $action }: { $agent } (एजेंट चुनने के लिए राइट-क्लिक करें या देर तक दबाएँ)
app-no-server-launches = कोई भी वर्किंग सर्वर सेशन शुरू नहीं कर सकता।
app-folder-missing = फ़ोल्डर डालें।
app-launched = शुरू हो गया
app-launched-warning = शुरू हो गया ({ $warning })
app-launch-failed = शुरू नहीं हो सका
app-launch-failed-why = शुरू नहीं हो सका: { $error }
app-not-launched = शुरू नहीं हो सका।
app-not-launched-in = “{ $worktree }” में नया सेशन: { $why }
app-unknown-reason = वजह पता नहीं है
app-register-folder-in-panel = यह फ़ोल्डर साइडबार में “रिपॉज़िटरी जोड़ें” से जोड़ा जा सकता है।
app-register-folder-in-menu = यह फ़ोल्डर फ़िल्टर मेन्यू में “रिपॉज़िटरी जोड़ें या हटाएँ…” से जोड़ा जा सकता है।

## The open session (src/ui/mod.rs)

app-result-lost = नतीजा आने से पहले कनेक्शन टूट गया। अगर यह नहीं पहुँचा है, तो फिर से भेजें।
app-refused = gasho-hub ने इसे स्वीकार नहीं किया: { $error }
app-send-failed = भेजा नहीं जा सका
app-send-failed-why = भेजा नहीं जा सका: { $error }
app-not-sent = भेजा नहीं जा सका।
app-sent-unknown = Gasho सर्वर से कनेक्शन टूट गया, इसलिए हो सकता है कि आपका प्रॉम्प्ट न भेजा गया हो। Claude के काम करते समय पहुँचा प्रॉम्प्ट, काम पूरा होने के बाद बातचीत में दिखता है। अगर वह न दिखे, तो उसे वापस मैसेज बॉक्स में डालकर फिर से भेजें।
app-sent-unknown-unread = Gasho सर्वर से कनेक्शन टूट गया, इसलिए हो सकता है कि आपका प्रॉम्प्ट न भेजा गया हो। Claude के काम करते समय पहुँचा प्रॉम्प्ट, काम पूरा होने के बाद बातचीत में दिखता है। कनेक्शन टूटे रहने के दौरान हुई बातचीत लोड करने के लिए ऊपर स्क्रोल करें। अगर वह वहाँ भी न हो, तो उसे वापस मैसेज बॉक्स में डालकर फिर से भेजें।
app-hub-connection-lost = gasho-hub से कनेक्शन टूट गया।
app-resume-unknown = कनेक्शन टूट गया, इसलिए हो सकता है कि सेशन फिर से शुरू न हुआ हो।
app-stopped = बीच में रोका गया
app-stop-failed = बीच में नहीं रोका जा सका
app-task-not-stopped = रोका नहीं जा सका।
app-task-stop-failed = रोका नहीं जा सका
app-not-answered = जवाब नहीं भेजा जा सका।
app-cancel-failed = रद्द नहीं किया जा सका
app-background-not-kept = यह सेव नहीं हो सका कि बैकग्राउंड की सूची खुली है या बंद। { $error }
app-skills-outdated = इस वर्किंग सर्वर का gasho-daemon पुराना है, इसलिए स्किल के सुझाव नहीं दिखाए जा सकते। gasho-daemon अपडेट करें।
app-skills-failed = स्किल लोड नहीं हो सकीं: { $error }
app-skills-not-loaded = वजह पता नहीं है
app-skills-loading = स्किल लोड हो रही हैं…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = इस सेशन में फ़ाइलें अटैच नहीं की जा सकतीं।
app-attach-remove = इस सेशन में फ़ाइलें अटैच नहीं की जा सकतीं। अटैचमेंट हटाएँ।
app-attach-pick = अटैच करने के लिए फ़ाइलें चुनें
app-attach-pick-failed = फ़ाइल चुनने की विंडो नहीं खोली जा सकी: { $error }
app-save-where-failed = सेव करने की विंडो नहीं खोली जा सकी: { $error }
app-file-saved = सेव हो गई: { $path }
app-file-not-saved = सेव नहीं हो सकी: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = पिछली बातचीत लोड नहीं हो सकी।
app-history-not-reopened = बातचीत फिर से नहीं खोली जा सकी।
app-history-read-failed = इतिहास लोड नहीं हो सका। { $error }
app-history-resume-failed = फिर से शुरू नहीं हो सका। { $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = लॉग आउट नहीं हो सका: { $error }
app-not-marked-read = पढ़ा हुआ मार्क नहीं किया जा सका: { $error }
app-worktree-not-moved = “{ $worktree }” को दूसरी जगह नहीं ले जाया जा सका ({ $reason })।
app-sidebar-not-kept = साइडबार की स्थिति सेव नहीं हो सकी। { $error }

## An agent on a working server (src/state.rs)

app-agent-available = उपलब्ध
app-agent-logged-out = लॉग इन नहीं है
app-agent-unknown = जाँच नहीं हो सकी
app-agy-missing = agy नहीं मिला (इसे PATH में रखें या GASHO_AGY_BIN में इसका पाथ दें)
app-agy-hub-outdated = इसे इस्तेमाल करने के लिए Gasho सर्वर को { $version } या उसके बाद के वर्शन पर अपडेट करें

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = खुला है
app-ref-draft = ड्राफ़्ट
app-ref-done = पूरा हुआ
app-ref-not-planned = योजना में नहीं
app-ref-merged = मर्ज किया गया
app-ref-closed = बंद किया गया
app-ref-issue-opened = ने इसे { $date } को खोला
app-ref-pr-opened = ने इसे { $date } को खोला
app-ref-pr-merged = · { $date } को बंद हुआ
app-ref-files = { $count ->
    [one] { $count } फ़ाइल
   *[other] { $count } फ़ाइलें
}
app-ref-no-changes = कोई बदलाव नहीं
app-ref-sub-issues = सब-इश्यू { $done }/{ $total }
app-ref-no-sub-issues = कोई सब-इश्यू नहीं
app-ref-comments = { $count } कमेंट
app-ref-closed-on = { $date } को बंद हुआ
app-ref-missing = #{ $number } नहीं मिला
app-ref-failed = GitHub से लोड नहीं हो सका
app-ref-gh-logged-out = इस मशीन पर gh लॉग इन नहीं है। इसे देखने के लिए टर्मिनल में gh auth login चलाएँ।
app-ref-rate-limit = API की सीमा पूरी हो गई। थोड़ी देर बाद फिर से कोशिश करें।
app-ref-gh-missing = इस मशीन पर gh इंस्टॉल नहीं है।

## Small parts

app-resize-tip = चौड़ाई बदलने के लिए ड्रैग करें (रीसेट करने के लिए डबल-क्लिक करें)
app-undo = पहले जैसा करें
app-badge = { $count } सेशन आपके इंतज़ार में
app-desktop-comment = { $name } का नेटिव ऐप

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = सेटिंग फ़ाइल की जगह तय नहीं हो पा रही है ({ $variable } सेट करें)
app-config-failed = सेटिंग फ़ाइल पढ़ी या लिखी नहीं जा सकती: { $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = इस डिवाइस का रजिस्ट्रेशन अब मान्य नहीं है। इसे फिर से रजिस्टर करें।
app-hub-too-old = यह gasho-hub बहुत पुराना है। इसका प्रोटोकॉल { $protocol } है और यह ऐप { $from }–{ $to } के साथ काम करता है।
app-hub-too-new = यह GPUI ऐप बहुत पुराना है। gasho-hub का प्रोटोकॉल { $protocol } है और यह ऐप { $from }–{ $to } के साथ काम करता है।
app-hub-url = URL http:// या https:// से शुरू होना चाहिए: { $url }
app-hub-not-there = { $url } gasho-hub की तरह जवाब नहीं देता ({ $why })। { $then }
app-hub-not-where-told = { $url } ने { $hub } का पता दिया, लेकिन वह gasho-hub की तरह जवाब नहीं देता ({ $why })
app-hub-no-answer = कनेक्ट नहीं हो पा रहा है: { $error }
app-hub-unreachable = gasho-hub से कनेक्ट नहीं हो पा रहा है: { $error }
app-hub-status = { $what } से { $status } मिला
app-hub-status-why = gasho-hub से { $status } मिला: { $why }
app-hub-odd-answer = { $path } का जवाब gasho-hub के जवाब जैसा नहीं है
app-hub-not-ok = { $path } से ok: false मिला
app-hub-path-unread = { $path } नहीं पढ़ा जा सकता: { $error }
app-hub-not-json = { $path } का जवाब { "{" }"hub"{ "}" } वाला JSON नहीं है
app-hub-not-url = { $path } में hub कोई URL नहीं है: { $value }
app-hub-no-cookie = gasho-hub के जवाब में gasho_device कुकी नहीं है
app-hub-answer-unread = जवाब नहीं पढ़ा जा सकता: { $error }
app-hub-file-unread = फ़ाइल नहीं पढ़ी जा सकी ({ $status })
app-hub-file-unread-why = फ़ाइल नहीं पढ़ी जा सकी ({ $status }): { $why }
app-hub-file-cut = पूरी फ़ाइल नहीं पढ़ी जा सकी: { $error }
app-hub-file-too-large = फ़ाइल बहुत बड़ी है (सीमा: { $limit } MiB)
app-hub-image-failed = इमेज नहीं पढ़ी जा सकी: { $error }
app-hub-image-unread = इमेज नहीं पढ़ी जा सकी ({ $status })
app-hub-download-failed = फ़ाइल डाउनलोड नहीं हो सकी ({ $status })
app-hub-download-failed-why = फ़ाइल डाउनलोड नहीं हो सकी ({ $status }): { $why }
app-hub-save-cut = पूरी फ़ाइल सेव नहीं हो सकी: { $error }
app-hub-save-not-placed = फ़ाइल को सेव करने की जगह पर नहीं रखा जा सका: { $error }
app-hub-no-temporary = अस्थायी फ़ाइल नहीं बनाई जा सकी
app-hub-no-temporary-why = अस्थायी फ़ाइल नहीं बनाई जा सकी: { $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = { $url } से कनेक्ट नहीं हो पा रहा है: { $error }
app-ws-cookie = सेव किया गया टोकन कुकी में नहीं डाला जा सकता
app-ws-no-wait = WebSocket के इंतज़ार की व्यवस्था नहीं बनाई जा सकती: { $error }
app-ws-no-thread = WebSocket का थ्रेड शुरू नहीं किया जा सकता: { $error }
app-ws-over = gasho-hub से कनेक्शन बंद है
app-ws-handshake = हैंडशेक का समय खत्म हो गया
app-ws-ping = gasho-hub ping का जवाब नहीं देता
app-ws-closed = gasho-hub ने कनेक्शन बंद कर दिया
app-ws-closed-code = gasho-hub ने कनेक्शन बंद कर दिया ({ $code })
app-ws-closed-why = gasho-hub ने कनेक्शन बंद कर दिया ({ $code }: { $reason })
app-ws-kind = इस तरह के कनेक्शन का इंतज़ार नहीं किया जा सकता
app-ws-address = { $host } का पता नहीं मिला
