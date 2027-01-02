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
app-notice-done = जवाब पूरा हुआ
app-notice-permission = आपका इंतज़ार है
app-notice-idle = इनपुट के लिए तैयार है
app-notice-error = गड़बड़ी की वजह से रुक गया
app-notification-open = खोलें

## Before the connection (src/ui/auth.rs)

app-connecting = Gasho सर्वर से कनेक्ट हो रहा है…
app-connect-failed = Gasho सर्वर से कनेक्ट नहीं हो पा रहा है
app-connect-failed-note = अपने-आप फिर से कोशिश की जा रही है। अगर आपने URL बदला है, तो “फिर से कनेक्ट करें” दबाएँ।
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
app-list-unread-newer = Gasho सर्वर (gasho-hub) से मिली नई सूची नहीं पढ़ी जा सकी। यहाँ पिछली सूची दिख रही है, इसलिए इसकी कुछ जानकारी पुरानी है।
app-list-unread-first = Gasho सर्वर (gasho-hub) से मिली सूची नहीं पढ़ी जा सकी, इसलिए वर्किंग सर्वर और सेशन नहीं दिखाए जा सकते।
app-list-unread-update = { $told } GPUI ऐप और Gasho सर्वर को सबसे नए वर्शन पर अपडेट करें।
app-list-unread = सूची नहीं पढ़ी जा सकी।

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

app-update-by-hand = { $version } उपलब्ध है। जिस तरीके से ऐप इंस्टॉल किया था, उसी से अपडेट करें।
app-update-by-package = { $version } उपलब्ध है। इस कमांड से अपडेट करें।
app-update-move-app = { $version } उपलब्ध है। यहाँ से अपडेट करने के लिए, { $app }.app को “ऐप्लिकेशन” फ़ोल्डर में ले जाएँ और फिर से खोलें।
app-update-downloading = { $version } डाउनलोड हो रहा है ({ $percent }%)
app-update-checking = { $version } की जाँच हो रही है…
app-update-ready = { $version } तैयार है। ऐप फिर से खोलने पर, जो टेक्स्ट आपने नहीं भेजा है, वह खो जाएगा।
app-update-ready-unsaved = { $version } तैयार है। ऐप फिर से खोलने पर, जो टेक्स्ट आपने नहीं भेजा है और फ़ाइलों के जो बदलाव सेव नहीं किए हैं, वे खो जाएँगे।
app-update-leave = फिर से खोलें
app-update-leaving = { $version } के साथ फिर से खुल रहा है…
app-update-failed = { $version } पर अपडेट नहीं हो सका। { $why }।
app-update-again = फिर से कोशिश करें
app-update-open-release = रिलीज़ खोलें
app-update-did-not-start = { $version } शुरू नहीं हुआ, इसलिए ऐप को वापस { $this } पर लाया गया।
app-update-not-put = ऐप को { $version } से नहीं बदला जा सका, इसलिए वह { $this } में ही फिर से खुला।

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = होम
app-worktree-not-listed = यह worktree साइडबार में नहीं है।
app-worktree-empty = इस worktree में कोई सेशन नहीं है। टैब के दाईं ओर + से नया सेशन शुरू करें या बाईं ओर इतिहास से कोई पिछली बातचीत फिर से खोलें।
app-worktree-empty-without-tabs = इस worktree में कोई सेशन नहीं है। नया सेशन शुरू करें या ऊपर वाली पंक्ति में बाईं ओर इतिहास से कोई पिछली बातचीत फिर से खोलें।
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
app-palette-next-session = अगले सेशन पर जाएँ
app-palette-no-next-session = यह साइडबार का आखिरी सेशन है।
app-palette-previous-session = पिछले सेशन पर जाएँ
app-palette-no-previous-session = यह साइडबार का पहला सेशन है।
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
app-folder-missing = फ़ोल्डर डालें।
app-launched = शुरू हो गया
app-launched-warning = शुरू हो गया ({ $warning })
app-not-launched = शुरू नहीं हो सका।
app-not-launched-in = “{ $worktree }” में नया सेशन: { $why }
app-unknown-reason = वजह पता नहीं है
app-register-folder-in-panel = यह फ़ोल्डर साइडबार में “रिपॉज़िटरी जोड़ें” से जोड़ा जा सकता है।
app-register-folder-in-menu = यह फ़ोल्डर फ़िल्टर मेन्यू में “रिपॉज़िटरी जोड़ें या हटाएँ…” से जोड़ा जा सकता है।

## The open session (src/ui/mod.rs)

app-send-failed = भेजा नहीं जा सका
app-not-sent = भेजा नहीं जा सका।
app-task-not-stopped = रोका नहीं जा सका।
app-not-answered = जवाब नहीं भेजा जा सका।
app-cancel-failed = रद्द नहीं किया जा सका।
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

## Told over the page (src/ui/mod.rs)

app-log-out-failed = लॉग आउट नहीं हो सका: { $error }
app-worktree-not-moved = { $worktrees } को दूसरी जगह नहीं ले जाया जा सका ({ $reason })।
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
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
app-settings-not-kept = सेटिंग सेव नहीं हो सकीं। { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = यह डिवाइस रजिस्टर नहीं है।
app-hub-shuts-out = Gasho सर्वर इस डिवाइस के नेटवर्क से कनेक्शन की अनुमति नहीं देता। सर्वर की सेटिंग (GASHO_ALLOW_NETS) जाँचें या https:// वाला URL इस्तेमाल करें।
app-hub-too-old = यह gasho-hub बहुत पुराना है। इसका प्रोटोकॉल { $protocol } है और यह ऐप { $from }–{ $to } के साथ काम करता है।
app-hub-too-new = यह GPUI ऐप बहुत पुराना है। gasho-hub का प्रोटोकॉल { $protocol } है और यह ऐप { $from }–{ $to } के साथ काम करता है।
app-hub-url = URL http:// या https:// से शुरू होना चाहिए: { $url }
app-hub-not-there = { $url } Gasho सर्वर की तरह जवाब नहीं देता ({ $why })। { $then }
app-hub-not-where-told = { $url } ने { $hub } का पता दिया, लेकिन वह Gasho सर्वर की तरह जवाब नहीं देता ({ $why })
app-hub-unreachable = Gasho सर्वर से कनेक्ट नहीं हो पा रहा है।
app-hub-status = { $path } से { $status } मिला
app-hub-status-alone = Gasho सर्वर से { $status } मिला
app-hub-status-why = Gasho सर्वर से { $status } मिला: { $why }
app-hub-odd-answer = { $path } का जवाब Gasho सर्वर के जवाब जैसा नहीं है
app-hub-not-ok = { $path } से ok: false मिला
app-hub-not-json = { $path } का जवाब { "{" }"hub"{ "}" } वाला JSON नहीं है
app-hub-not-url = { $path } में hub कोई URL नहीं है: { $value }
app-hub-redirect-not-followed = { $path } किसी और पते पर रीडायरेक्ट करता है, लेकिन यह ऐप अपने-आप वहाँ कनेक्ट नहीं होता। अगर आपने सर्वर की जगह बदली है, तो नए URL से फिर से रजिस्टर करें।
app-hub-not-followed = { $path } ने { $hub } का पता दिया, लेकिन यह ऐप अपने-आप उससे कनेक्ट नहीं होता। अगर आपने सर्वर की जगह बदली है, तो नए URL से फिर से रजिस्टर करें।
app-hub-no-cookie = Gasho सर्वर के जवाब में gasho_device कुकी नहीं है
app-hub-refused-too-often = बहुत ज़्यादा बार कोशिश की गई। कुछ मिनट रुकें, फिर कोड दोबारा डालें।
app-hub-refused-code = कोड गलत है, पहले ही इस्तेमाल हो चुका है या उसका समय खत्म हो गया है।
app-hub-refused = गड़बड़ी ({ $status }): { $why }
app-hub-answer-unread = जवाब नहीं पढ़ा जा सकता: { $error }
app-hub-file-unread = फ़ाइल नहीं पढ़ी जा सकी ({ $status })
app-hub-file-unread-why = फ़ाइल नहीं पढ़ी जा सकी ({ $status }): { $why }
app-hub-file-cut = पूरी फ़ाइल नहीं पढ़ी जा सकी: { $error }
app-hub-file-cut-or-changed = कनेक्शन बीच में टूट गया, या पढ़ते समय फ़ाइल बदल गई
app-hub-file-size-unknown = फ़ाइल का साइज़ पता नहीं चल सका
app-hub-file-refused = वर्किंग सर्वर यह फ़ाइल नहीं पढ़ सका (403)
app-hub-file-gone = फ़ाइल मौजूद नहीं है (मिटा दी गई या कहीं और ले जाई गई)
app-hub-file-offline = वर्किंग सर्वर ऑफ़लाइन होने से फ़ाइल नहीं पढ़ी जा सकी (503)
app-hub-file-no-answer = वर्किंग सर्वर से जवाब नहीं मिला (504)
app-hub-file-too-large = फ़ाइल बहुत बड़ी है (सीमा: { $limit } MiB)
app-hub-image-failed = इमेज नहीं पढ़ी जा सकी: { $error }
app-hub-image-unread = इमेज नहीं पढ़ी जा सकी ({ $status })
app-hub-download-failed = फ़ाइल डाउनलोड नहीं हो सकी ({ $status })
app-hub-download-failed-why = फ़ाइल डाउनलोड नहीं हो सकी ({ $status }): { $why }
app-hub-save-cut = पूरी फ़ाइल सेव नहीं हो सकी: { $error }
app-hub-save-not-placed = फ़ाइल को सेव करने की जगह पर नहीं रखा जा सका: { $error }
app-hub-no-temporary = अस्थायी फ़ाइल नहीं बनाई जा सकी
app-hub-no-temporary-why = अस्थायी फ़ाइल नहीं बनाई जा सकी: { $error }
app-hub-no-connection = gasho-hub से कनेक्ट नहीं हो पा रहा है: { $error }
app-hub-component-refused = कंपोनेंट डाउनलोड नहीं हो सका ({ $status })
app-hub-component-refused-why = कंपोनेंट डाउनलोड नहीं हो सका ({ $status }): { $why }
app-hub-component-failed = कंपोनेंट डाउनलोड नहीं हो सका: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = एक और अपडेट चल रहा है। उसके पूरा होने तक इंतज़ार करें।
app-update-unreachable = डाउनलोड साइट से कनेक्ट नहीं हो पा रहा है: { $error }
app-update-status = डाउनलोड साइट से { $status } मिला
app-update-answer-unread = डाउनलोड साइट का जवाब नहीं पढ़ा जा सकता: { $error }
app-update-cut = डाउनलोड बीच में ही रुक गया: { $error }
app-update-no-folder = अपडेट के लिए फ़ोल्डर नहीं बनाया जा सकता: { $error }
app-update-no-lock = अपडेट के लिए लॉक नहीं लिया जा सकता: { $error }
app-update-not-written = डाउनलोड की गई फ़ाइल सेव नहीं की जा सकती: { $error }
app-update-wrong-size = { $file } का साइज़ { $came } B है, जबकि डाउनलोड साइट के मुताबिक इसे { $told } B होना चाहिए
app-update-wrong-sha256 = { $file } का SHA-256 डाउनलोड साइट पर दिए गए SHA-256 से मेल नहीं खाता
app-update-not-unpacked = { $file } को अनपैक नहीं किया जा सकता: { $error }
app-update-bad-path = आर्काइव में कोई लिंक है या ऐसा पाथ है जो आर्काइव के बाहर जाता है: { $path }
app-update-without-app = { $file } में यह ऐप नहीं है
app-update-no-program = आर्काइव में चलाने लायक कोई प्रोग्राम नहीं है
app-update-not-run = नया वर्शन नहीं चलाया जा सकता: { $error }
app-update-run-failed = नया वर्शन नहीं चलाया जा सकता ({ $status })
app-update-says-nothing = नया वर्शन यह नहीं बताता कि वह कौन-सा ऐप है
app-update-says-unread = नए वर्शन का जवाब नहीं पढ़ा जा सकता
app-update-other-app = आर्काइव में { $told } नहीं, बल्कि { $found } है
app-update-not-started = अपडेट की प्रोसेस शुरू नहीं की जा सकती: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = { $url } से कनेक्ट नहीं हो पा रहा है: { $error }
app-ws-cookie = सेव किया गया टोकन कुकी में नहीं डाला जा सकता
app-ws-no-wait = WebSocket के इंतज़ार की व्यवस्था नहीं बनाई जा सकती: { $error }
app-ws-no-thread = WebSocket का थ्रेड शुरू नहीं किया जा सकता: { $error }
app-ws-handshake = हैंडशेक का समय खत्म हो गया
app-ws-ping = gasho-hub ping का जवाब नहीं देता
app-ws-closed = gasho-hub ने कनेक्शन बंद कर दिया
app-ws-closed-code = gasho-hub ने कनेक्शन बंद कर दिया ({ $code })
app-ws-closed-why = gasho-hub ने कनेक्शन बंद कर दिया ({ $code }: { $reason })
app-ws-cut = gasho-hub से कनेक्शन टूट गया
app-ws-kind = इस तरह के कनेक्शन का इंतज़ार नहीं किया जा सकता
app-ws-address = { $host } का पता नहीं मिला
app-ws-full = gasho-hub मैसेज नहीं ले रहा है, इसलिए नहीं भेजा जा सका
app-ws-too-large = मैसेज बहुत बड़ा है, इसलिए नहीं भेजा जा सका

## Errors of the page the app is in, on the web (src/web_host.rs)

app-page-no-host = पेज में gashoHost नहीं है
app-page-version = gashoHost के वर्शन मेल नहीं खाते (पेज: { $page }, यह ऐप: { $app })
app-page-stopped = ऐप रुक गया: { $error }
app-page-no-reason = पेज ने कोई वजह नहीं बताई
app-page-no-answer = पेज ने जवाब नहीं दिया
app-direct-registers-both = इस मशीन का gasho-daemon भी साथ में रजिस्टर होगा, और हेडिंग और सेटिंग बनी रहेंगी।
app-direct-back = रजिस्टर किए बिना इस्तेमाल करें
app-direct-moved = इस मशीन का gasho-daemon एक Gasho सर्वर पर रजिस्टर हो गया है। जहाँ छोड़ा था वहीं से जारी रखने के लिए यह डिवाइस भी रजिस्टर करें।
app-direct-not-registered = इस मशीन का gasho-daemon रजिस्टर नहीं हो सका: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = Android ऐप ने कोई होस्ट नहीं दिया
