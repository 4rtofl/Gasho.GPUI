# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] Gasho के बाहर { $count } बातचीत खुली है
   *[other] Gasho के बाहर { $count } बातचीत खुली हैं
}
tabs-outside-move = Gasho में ले जाएँ

## The tabs

tabs-header-hide = हेडर छिपाएँ
tabs-header-show = हेडर दिखाएँ
tabs-launch = इस worktree में नया सेशन शुरू करें
tabs-delete-asks = मिटाएँ…
tabs-session-of-account = { $session } ({ $account })
tabs-account = अकाउंट: { $account }
tabs-background = { $count ->
    [one] बैकग्राउंड में { $count } टास्क चल रहा है
   *[other] बैकग्राउंड में { $count } टास्क चल रहे हैं
}
tabs-order-not-saved = टैब का क्रम सेव नहीं हो सका। { $error }
tabs-not-pinned = टैब पिन नहीं हो सका।
tabs-not-unpinned = टैब अनपिन नहीं हो सका।
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = पिछली बातचीत फिर से खोलें
tabs-history = पिछली बातचीत
tabs-history-agent-account = { $agent } अकाउंट
tabs-history-own-account = बातचीत वाला अकाउंट
tabs-history-loading = लोड हो रहा है…
tabs-history-untitled = (बिना शीर्षक की बातचीत)
tabs-history-empty = फिर से खोलने के लिए कोई पिछली बातचीत नहीं है।
tabs-history-open = खोलें

## The header

tabs-home = होम
tabs-session-account = इस सेशन का अकाउंट (डिफ़ॉल्ट नहीं)
tabs-session-api = इस सेशन का API कनेक्शन ({ $model })
tabs-header-account = अकाउंट: { $account }
tabs-files = फ़ाइलें
tabs-files-tip = इस सेशन के फ़ोल्डर की फ़ाइलें खोलें
tabs-last-active = पिछली गतिविधि: { $ago }
tabs-cost = खर्च ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = कई रिपॉज़िटरी…
tabs-repos-tip = GitHub पर खोलने के लिए रिपॉज़िटरी चुनें
tabs-repos-count = रिपॉज़िटरी ({ $count })
tabs-repo-on-github = GitHub पर खोलें
tabs-repo-without-github = GitHub पर नहीं है
tabs-repo-without-github-tip = इसका कोई GitHub रिमोट (origin) नहीं है
tabs-branches = ब्रांच…
tabs-branches-tip = ब्रांच ग्राफ़ खोलें और अलग-अलग रिपॉज़िटरी देखें
tabs-branch-tip = ब्रांच ग्राफ़ खोलें
tabs-branch-on-github = GitHub पर खोलें

tabs-island-more = प्लगइन के पैनल
tabs-island-close = हेडर समेटें
