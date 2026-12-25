# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } टूल कॉल
conversation-tool-input = इनपुट
conversation-tool-result = नतीजा ({ $count } कैरेक्टर)
conversation-tool-error = गड़बड़ी ({ $count } कैरेक्टर)
conversation-tool-result-label = नतीजा
conversation-tool-no-result = (अभी नहीं आया)
conversation-tool-no-output = (कोई आउटपुट नहीं)
conversation-tool-failed = गड़बड़ी
conversation-tools-failed = { $count ->
    [one] { $count } गड़बड़ी
   *[other] { $count } गड़बड़ियाँ
}
conversation-subagent = सबएजेंट
conversation-copy = कॉपी करें
conversation-copied = कॉपी हो गया

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = वर्किंग सर्वर ऑफ़लाइन है, इसलिए बातचीत लोड नहीं हो सकती। सर्वर के कनेक्ट होने पर यह लोड हो जाएगी।
conversation-not-loaded = बातचीत लोड नहीं हो सकी: { $error }
conversation-empty = अभी कोई मैसेज नहीं है
conversation-loading-older = पिछले मैसेज लोड हो रहे हैं…

## Lines of the conversation

conversation-unreadable = यह लाइन नहीं दिखाई जा सकती
conversation-interrupted = बीच में रोका गया
conversation-summarized = बातचीत का सारांश बनाया गया
conversation-link-disabled = सुरक्षा के लिए लिंक बंद किया गया

## What the person sent

conversation-sent = आपके भेजे मैसेज
conversation-image = इमेज
conversation-pending-command = चलने का इंतज़ार है (काम पूरा होने पर चलेगा)
conversation-pending-running = चल रहा है…
conversation-pending-message = भेजे जाने का इंतज़ार है (काम पूरा होने पर भेजा जाएगा)
conversation-pending-step = भेजे जाने का इंतज़ार है (मौजूदा चरण के बाद पहुँचेगा)

## Files and images

conversation-press-to-show = { $name } (देखने के लिए क्लिक करें)
conversation-press-to-save = { $name } (सेव करने के लिए क्लिक करें)
conversation-press-to-enlarge = { $name } (बड़ा देखने के लिए क्लिक करें)
conversation-files-offline = वर्किंग सर्वर ऑफ़लाइन है, इसलिए फ़ाइलें सेव नहीं की जा सकतीं।
conversation-media-offline = वर्किंग सर्वर ऑफ़लाइन है, इसलिए इमेज और वीडियो नहीं दिखाए जा सकते।
conversation-media-files-offline = वर्किंग सर्वर ऑफ़लाइन है, इसलिए इमेज और वीडियो नहीं दिखाए जा सकते और फ़ाइलें सेव नहीं की जा सकतीं।
conversation-files-not-sent = नहीं भेजा जा सका: { $error }
conversation-no-reason = (कोई वजह दर्ज नहीं है)
conversation-image-named = इमेज: { $name }
conversation-image-unsupported = { $name }: यह फ़ॉर्मैट नहीं दिखाया जा सकता ({ $type })
conversation-image-missing = { $name }: नहीं दिखाया जा सकता (हो सकता है कि फ़ाइल मिटा दी गई हो या कहीं और ले जाई गई हो)
conversation-type-unknown = अज्ञात प्रकार

## An image over the whole window

conversation-viewer-previous = पिछली (←)
conversation-viewer-next = अगली (→)
conversation-viewer-unsupported = यह फ़ॉर्मैट नहीं दिखाया जा सकता ({ $type })
conversation-viewer-missing = नहीं दिखाया जा सकता (हो सकता है कि फ़ाइल मिटा दी गई हो या कहीं और ले जाई गई हो)
conversation-viewer-unreadable = इमेज नहीं पढ़ी जा सकी। हो सकता है कि फ़ाइल अब मौजूद न हो या वर्किंग सर्वर कनेक्ट न हो।
conversation-viewer-scale = ज़ूम
conversation-viewer-fit = फ़िट करें
conversation-viewer-fit-tip = पूरी इमेज को स्क्रीन में फ़िट करें
