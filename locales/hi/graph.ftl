# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = ब्रांच ग्राफ़
graph-branches-not-kept = यह सेव नहीं हो सका कि ब्रांच की सूची खुली है या बंद। { $error }

## The folder as it is now, under the title

graph-detached = किसी ब्रांच पर नहीं (detached HEAD)
graph-read-at = { $time } बजे लोड हुआ
graph-changes = कमिट न किए गए बदलाव: { $changes }
graph-staged = { $count } स्टेज्ड
graph-unstaged = { $count } अनस्टेज्ड
graph-untracked = { $count } अनट्रैक्ड
graph-no-changes = सभी बदलाव कमिट हो चुके हैं

## Branches

graph-branches = ब्रांच ({ $count })
graph-checked-out = चेक आउट है
graph-open-on-github = GitHub पर खोलें
graph-no-upstream = अपस्ट्रीम नहीं है
graph-upstream-gone = अपस्ट्रीम मिटाई गई
graph-upstream-gone-tip = { $upstream } को मिटा दिया गया है
graph-in-sync = सिंक में है
graph-in-sync-tip = { $upstream } के बराबर
graph-ahead = { $count ->
    [one] { $count } कमिट { $upstream } पर पुश होना बाकी है
   *[other] { $count } कमिट { $upstream } पर पुश होने बाकी हैं
}
graph-behind = { $count ->
    [one] { $upstream } से { $count } कमिट पुल होना बाकी है
   *[other] { $upstream } से { $count } कमिट पुल होने बाकी हैं
}

## Commits

graph-commits = कमिट
graph-no-commits = अभी कोई कमिट नहीं है।
graph-truncated = सबसे नए { $count } कमिट दिखाए जा रहे हैं।
graph-open-commit = GitHub पर कमिट खोलें
graph-head-detached = HEAD (किसी ब्रांच पर नहीं)
graph-ref-checked-out = { $name } (चेक आउट है)
graph-ref-synced = { $name }। { $upstream } वाला ही कमिट
graph-ref-checked-out-synced = { $name } (चेक आउट है)। { $upstream } वाला ही कमिट
graph-ref-remote = { $name } (रिमोट)
graph-ref-tag = टैग { $name }
