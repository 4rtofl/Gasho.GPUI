# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = IntegratedBrowser खोलें
browser-close = IntegratedBrowser बंद करें
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = IntegratedBrowser खोलें (कंट्रोल { $agent } के पास है)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = नया टैब
browser-close-tab = टैब बंद करें
browser-widen = बातचीत के ऊपर फैलाएँ
browser-put-beside = बातचीत के बगल में वापस रखें
browser-go-forward = आगे जाएँ
browser-stop-loading = रोकें
browser-more-actions = अन्य
browser-address-hint = URL या पोर्ट नंबर

## The menu

browser-page-width = पेज की चौड़ाई
browser-width-of-panel = पैनल की चौड़ाई
browser-width-of-tablet = टैबलेट
browser-width-of-phone = फ़ोन
browser-open-in-default = डिफ़ॉल्ट ब्राउज़र में खोलें
browser-clear-site-data = कुकी और सेव किया गया डेटा मिटाएँ

## The pages offered

browser-ports = इस्तेमाल हो रहे पोर्ट
browser-ports-of = { $server } पर इस्तेमाल हो रहे पोर्ट
browser-recent-pages = हाल के पेज

## Why there is no page

browser-starting = ब्राउज़र खोला जा रहा है…
browser-not-opened = ब्राउज़र नहीं खोला जा सका
browser-no-chromium = Chromium इंस्टॉल नहीं है
browser-needs-chromium = ब्राउज़र इस्तेमाल करने के लिए { $server } पर Chromium डाउनलोड करना होगा।
browser-fetch-chromium = Chromium डाउनलोड करें
browser-fetching-chromium = Chromium डाउनलोड हो रहा है
browser-unreachable = { $place } से कनेक्ट नहीं हो पा रहा है
browser-port-unused = { $server } पर कोई प्रोग्राम इस पोर्ट पर कनेक्शन का इंतज़ार नहीं कर रहा है।
browser-open-place = { $place } खोलें
browser-reconnecting = Gasho सर्वर से फिर से कनेक्ट किया जा रहा है…
browser-server-unknown = इस वर्किंग सर्वर की कोई जानकारी नहीं है।
browser-old-daemon = इस वर्किंग सर्वर का gasho-daemon पुराना है, इसलिए ब्राउज़र नहीं खोला जा सकता। gasho-daemon अपडेट करें।
browser-session-gone = यह सेशन वर्किंग सर्वर पर नहीं है।

## Errors

browser-only-web = सिर्फ़ http और https वाले पते खोले जा सकते हैं।
browser-address-unreadable = यह पता पढ़ा नहीं जा सकता।
browser-address-too-long = यह पता बहुत लंबा है।
browser-not-copied = कॉपी नहीं हो सका। { $error }
browser-copied-in-part = चुना गया टेक्स्ट लंबा है, इसलिए सिर्फ़ पहले 100,000 कैरेक्टर कॉपी किए गए।
browser-paste-too-long = पेस्ट किया जाने वाला टेक्स्ट बहुत लंबा है (ज़्यादा से ज़्यादा 64 KB)।

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = सिर्फ़ पहले { $count } विकल्प दिखाए जा रहे हैं

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = कमेंट जोड़ें
browser-comment-end = खत्म करें (Esc)
browser-comment-hint = कमेंट लिखें
browser-comment-post-now = तुरंत पोस्ट
browser-comment-post = पोस्ट करें
browser-comment-put = जोड़ें
browser-comment-delete = मिटाएँ
browser-comment-maybe-sent = शायद नहीं भेजा गया
browser-comments-show = कमेंट की सूची दिखाएँ
browser-comments-hide = कमेंट की सूची बंद करें
browser-comments-post-all = सभी कमेंट पोस्ट करें
browser-comments-post-all-now = सभी पोस्ट करें
browser-comments-count = { $count } कमेंट
browser-comments-none = कोई कमेंट नहीं है।
browser-comments-not-sent = कमेंट नहीं भेजे जा सके
browser-comments-not-sent-why = कमेंट नहीं भेजे जा सके। { $why }
browser-session-takes-none = इस सेशन में अभी कुछ नहीं भेजा जा सकता।
browser-comments-answer-first = पहले सवाल या अनुमति के अनुरोध का जवाब दें, फिर पोस्ट करें।
browser-comments-too-long = एक बार में { $max } अक्षर तक भेजे जा सकते हैं। कमेंट कम करें या छोटे करें।
browser-comment-post-now-not-kept = “तुरंत पोस्ट” सेटिंग सेव नहीं हो सकी। { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = स्क्रीनशॉट लेकर बातचीत में अटैच करें
browser-console-attach = बातचीत में अटैच करें
browser-console-errors = { $count ->
    [one] कंसोल ({ $count } गड़बड़ी)
   *[other] कंसोल ({ $count } गड़बड़ियाँ)
}
browser-console-empty = अभी यहाँ कुछ नहीं है।

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = कंट्रोल { $agent } के पास है
browser-agent-held = कंट्रोल आपके पास है। { $agent } को इंतज़ार है
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = कंट्रोल लें
# The button beside browser-agent-held.
browser-agent-give = { $agent } को वापस दें

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = “{ $name }” पर इशारा करना
browser-cursor-click-of = “{ $name }” पर क्लिक करना
browser-cursor-click = क्लिक करना
browser-cursor-type-of = “{ $name }” में टाइप करना
browser-cursor-type = टाइप करना
browser-cursor-key-of = “{ $name }” में कुंजी दबाना
browser-cursor-key = कुंजी दबाना
browser-cursor-scroll-of = “{ $name }” को स्क्रोल करना
browser-cursor-scroll = स्क्रोल करना
browser-cursor-navigate-of = “{ $name }” को खोलना
browser-cursor-navigate = पेज खोलना
browser-cursor-read-of = “{ $name }” को पढ़ना
browser-cursor-read = पेज पढ़ना
browser-cursor-console-of = “{ $name }” का कंसोल पढ़ना
browser-cursor-console = कंसोल पढ़ना
browser-cursor-screenshot-of = “{ $name }” का स्क्रीनशॉट लेना
browser-cursor-screenshot = स्क्रीनशॉट लेना

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = ब्राउज़र की अनुमति
browser-ask = { $site } को कंट्रोल करना
# What senju-answer-session says under the pointer.
browser-ask-session-tip = यह सेशन खत्म होने तक ब्राउज़र में { $site } को खोलने और कंट्रोल करने दें

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = कुकी और सेव किया गया डेटा मिटाएँ?
browser-data-note = “{ $session }” के ब्राउज़र में खोली गई साइटों से आप लॉग आउट हो जाएँगे।
browser-data-clear-now = मिटाएँ
browser-data-clearing = मिटाया जा रहा है…
browser-data-not-open = ब्राउज़र खुला नहीं है।
