# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

viewer-open = ভিউয়ারে খুলুন
viewer-close = বন্ধ করুন (Esc)
viewer-open-elsewhere = অন্য অ্যাপে খুলুন
viewer-open-elsewhere-tip = এই ডিভাইসে শুধু পড়ার জন্য সেভ করে OS-এর ডিফল্ট অ্যাপে খুলুন
viewer-opening = খোলা হচ্ছে…
viewer-opened = ফাইলটি অন্য অ্যাপে পাঠানো হয়েছে। না খুললে সেভ করা ফাইলটি নিজে খুলুন: { $file }
viewer-not-opened = ফাইলটি অন্য অ্যাপে খোলা যায়নি: { $error }
viewer-folder-not-made = সেভ করার ফোল্ডার তৈরি করা যায়নি: { $error }
viewer-save = সেভ করুন
viewer-save-tip = এই ডিভাইসে সেভ করুন
viewer-save-tip-busy = অন্য একটি ফাইল সেভ হচ্ছে। সেটি শেষ হলে এটি সেভ করতে পারবেন।
viewer-saving = সেভ হচ্ছে…
viewer-kind = { $extension } ফাইল
viewer-kind-unknown = ফাইল
viewer-loading = লোড হচ্ছে…
viewer-empty = ফাইলটি খালি।
viewer-offline = ওয়ার্কিং সার্ভার অফলাইনে আছে, তাই ফাইলটি পড়া যাচ্ছে না। সংযুক্ত হলে আবার খুলুন।
viewer-too-large = ফাইলটি 50 MB-এর চেয়ে বড়, তাই ভেতরের অংশ দেখানো হচ্ছে না। এই ডিভাইসে সেভ করতে “সেভ করুন” চাপুন।
viewer-text-too-large = ফাইলটি খুব বড়, তাই ভেতরের অংশ দেখানো হচ্ছে না। টেক্সট সর্বোচ্চ 1 MB হতে পারে।
viewer-not-shown = এই ফরম্যাটের ফাইলের ভেতরের অংশ দেখানো যায় না।
viewer-not-shown-large = এই ফরম্যাটের ফাইলের ভেতরের অংশ দেখানো যায় না (টেক্সট ফাইল সর্বোচ্চ 1 MB হলে দেখানো যায়)।
viewer-not-text = UTF-8 টেক্সট হিসেবে পড়া যাচ্ছে না, তাই ভেতরের অংশ দেখানো যায় না। ফাইলটির এনকোডিং আলাদা, অথবা এটি টেক্সট নয়।
viewer-reader-stopped = ফাইলটি খোলা যায়নি। ভেতরের অংশ পড়ার প্রক্রিয়াটি মাঝপথে থেমে গেছে।
viewer-timed-out = ফাইলটি খোলা যায়নি। 30 সেকেন্ডেও পড়া শেষ না হওয়ায় থামানো হয়েছে।
viewer-given-up = ফাইলটি পড়া বন্ধ করা হয়েছে।

## A 3D model

viewer-model-broken = ফাইলটি নষ্ট, তাই খোলা যায়নি।
viewer-model-empty = ফাইলে কোনো 3D তল নেই, তাই দেখানো যায় না।
viewer-model-too-fine = মডেলটি অতিরিক্ত সূক্ষ্ম, তাই দেখানো যায় না।
viewer-model-too-complex = মডেলটি অতিরিক্ত জটিল, তাই দেখানো যায় না।
viewer-model-version = glTF { $version } ফাইল দেখানো যায় না। শুধু সংস্করণ 2 সমর্থিত।
viewer-model-needs = ফাইলটি অসমর্থিত { $name } ব্যবহার করে, তাই দেখানো যায় না।
viewer-model-elsewhere = বিষয়বস্তুর কিছু অংশ অন্য ফাইলে আছে, তাই দেখানো যায় না।
viewer-model-size = গভীরতা { $depth } × প্রস্থ { $width } × উচ্চতা { $height }
viewer-model-size-meters = গভীরতা { $depth } × প্রস্থ { $width } × উচ্চতা { $height } m
viewer-model-size-tip = এই ফাইলে দৈর্ঘ্যের একক বা কোন দিক উপরে, তা লেখা নেই। বেশির ভাগ 3D প্রিন্টিং সফটওয়্যার এগুলো mm হিসেবে পড়ে। মডেলটি { $up } অক্ষ উপরে রেখে দেখানো হয়েছে।
viewer-model-size-meters-tip = glTF-এর নিয়ম অনুযায়ী দৈর্ঘ্য মিটারে পড়া হয়। কিছু সফটওয়্যার রূপান্তর না করেই mm-এ এক্সপোর্ট করে।
viewer-model-triangles = ত্রিভুজ: { $count }
viewer-model-pictures-missing = যে টেক্সচার পড়া যায় না, তা শুধু রং দিয়ে দেখানো হয়।
viewer-model-front = সামনে
viewer-model-front-tip = সামনে থেকে দেখুন, পুরো মডেলসহ
viewer-model-top = উপর
viewer-model-top-tip = উপর থেকে দেখুন, পুরো মডেলসহ
viewer-model-side = পাশ
viewer-model-side-tip = ডান দিক থেকে দেখুন, পুরো মডেলসহ
viewer-model-flat-tip = মডেলটি সমতল, তাই এই দিক থেকে দেখা যায় না

viewer-font-name = { $name } ({ $english })
viewer-font-no-name = নাম দেওয়া নেই
viewer-font-weight = পুরুত্ব
viewer-font-weights = { $min }–{ $max } (দেখানো হচ্ছে { $shown })
viewer-font-style = { $style } ({ $weight })
viewer-font-maker = নির্মাতা
viewer-font-makers = { $designer }, { $manufacturer }
viewer-font-license = লাইসেন্স
viewer-font-not-said = দেওয়া নেই
viewer-font-field = নমুনার টেক্সট লিখুন
viewer-font-absent = এই ফন্টে নেই: { $kinds }।
viewer-font-separator = { ", " }
viewer-font-letters = লাতিন অক্ষর
viewer-font-digits = সংখ্যা
viewer-font-hiragana = হিরাগানা
viewer-font-kanji = কাঞ্জি
viewer-font-missing = □ মানে অক্ষরটি এই ফন্টে নেই।
viewer-font-colored = রঙে বা ছবি হিসেবে আঁকা অক্ষর ঠিকভাবে দেখানো যায় না।
viewer-font-broken = ফাইলটি খোলা যায়নি। এটি নষ্ট, অথবা ফন্ট ফাইল নয়।
viewer-font-only-images = যেসব ফন্টের অক্ষর ছবি হিসেবে থাকে, সেগুলো দেখানো যায় না।
viewer-font-too-detailed = অক্ষরগুলোর আকৃতি খুব বেশি সূক্ষ্ম, তাই এই ফন্ট দেখানো যায় না।
viewer-font-text-too-long = ফন্টের অক্ষরগুলোর আকৃতি সূক্ষ্ম, তাই এত লম্বা টেক্সট দেখানো যায় না। আরও ছোট টেক্সট লিখে দেখুন।

viewer-book-broken = ফাইলটি খোলা যায়নি। এটি নষ্ট, অথবা EPUB ফাইল নয়।
viewer-book-drm = এই ই-বুকটি DRM দিয়ে সুরক্ষিত, তাই খোলা যায় না। DRM কপি করা আটকায়।
viewer-book-no-chapter = এই অধ্যায়ের ফাইল পড়া যায় না, তাই লেখা দেখানো যাচ্ছে না।
viewer-book-empty-chapter = এই অধ্যায়ে দেখানোর মতো কোনো লেখা নেই।
viewer-book-broken-chapter = এই অধ্যায়ের ফাইল নষ্ট, তাই যতটুকু পড়া গেছে শুধু ততটুকু দেখানো হচ্ছে।
viewer-book-long-chapter = অধ্যায়টি বড়, তাই শুধু প্রথম অংশ দেখানো হচ্ছে।
viewer-book-many-pictures = এই অধ্যায়ে ছবি বেশি বা আঁকতে বেশি সময় লাগে, তাই কিছু ছবি দেখানো হচ্ছে না।
viewer-book-no-picture = ছবিটি দেখানো যায় না
viewer-book-no-picture-named = ছবিটি দেখানো যায় না: { $name }
viewer-book-chapter = অধ্যায় { $number }
viewer-book-contents = সূচিপত্র
viewer-book-text = লেখা
viewer-book-previous = আগের অধ্যায়
viewer-book-next = পরের অধ্যায়
viewer-book-smaller = লেখা ছোট করুন
viewer-book-larger = লেখা বড় করুন

viewer-json-search = নাম ও মান খুঁজুন
viewer-json-not-found = পাওয়া যায়নি
viewer-json-previous = আগেরটি
viewer-json-next = পরেরটি
viewer-json-copy-path = পথ কপি করুন
viewer-json-copy-value = মান কপি করুন
viewer-json-copied = কপি হয়েছে
viewer-json-line-broken = JSON হিসেবে পড়া যাচ্ছে না
viewer-json-broken = { $line } নম্বর লাইনে JSON-এর সিনট্যাক্স ভুল। ফাইলটি টেক্সট হিসেবে দেখানো হচ্ছে।
viewer-json-broken-large = { $line } নম্বর লাইনে JSON-এর সিনট্যাক্স ভুল। শুধু 1 MB পর্যন্ত ফাইল টেক্সট হিসেবে দেখানো যায়।
viewer-json-too-many = এই ফাইলে 600,000-এর বেশি আইটেম আছে, তাই এর বিষয়বস্তু দেখানো হচ্ছে না।
viewer-json-too-large = এই ফাইলটি খুব বড়, তাই এর বিষয়বস্তু দেখানো হচ্ছে না। JSON সর্বোচ্চ 10 MB হতে পারে।
viewer-notebook-not-one = এটি সঠিক Jupyter Notebook নয়। ফাইলটি টেক্সট হিসেবে দেখানো হচ্ছে।
viewer-notebook-not-one-large = এটি সঠিক Jupyter Notebook নয়। শুধু 1 MB পর্যন্ত ফাইল টেক্সট হিসেবে দেখানো যায়।
viewer-notebook-old = এই Jupyter Notebook পুরোনো ফরম্যাটের (nbformat 3 বা তার আগের), তাই সেলে ভাগ করে দেখানো যায় না। ফাইলটি টেক্সট হিসেবে দেখানো হচ্ছে।
viewer-notebook-old-large = এই Jupyter Notebook পুরোনো ফরম্যাটের (nbformat 3 বা তার আগের), তাই সেলে ভাগ করে দেখানো যায় না। শুধু 1 MB পর্যন্ত ফাইল টেক্সট হিসেবে দেখানো যায়।
viewer-notebook-empty = এই নোটবুকে কোনো সেল নেই।
viewer-notebook-more-cells = { $count ->
    [one] নোটবুকটি বড়, তাই বাকি { $count }টি সেল দেখানো হচ্ছে না।
   *[other] নোটবুকটি বড়, তাই বাকি { $count }টি সেল দেখানো হচ্ছে না।
}
viewer-notebook-large-cell = এই সেলটি খুব বড়, তাই দেখানো হচ্ছে না।
viewer-notebook-more-results = { $count ->
    [one] ফলাফল অনেক বেশি, তাই বাকি { $count }টি দেখানো হচ্ছে না।
   *[other] ফলাফল অনেক বেশি, তাই বাকি { $count }টি দেখানো হচ্ছে না।
}
viewer-notebook-more-lines = { $count ->
    [one] লেখাটি খুব লম্বা, তাই বাকি { $count }টি লাইন দেখানো হচ্ছে না।
   *[other] লেখাটি খুব লম্বা, তাই বাকি { $count }টি লাইন দেখানো হচ্ছে না।
}
viewer-notebook-html-cell = এই সেলটি HTML, তাই এখানে দেখানো যায় না।
viewer-notebook-html-cell-pictures = এই সেলটি HTML, তাই এখানে শুধু এর ছবিগুলো দেখানো হচ্ছে।
viewer-notebook-html-attachment = এই অ্যাটাচমেন্টটি HTML, তাই এখানে দেখানো যায় না।
viewer-notebook-html-attachment-pictures = এই অ্যাটাচমেন্টটি HTML, তাই এখানে শুধু এর ছবিগুলো দেখানো হচ্ছে।
viewer-notebook-html-result = এই ফলাফলটি HTML, তাই এখানে দেখানো যায় না।
viewer-notebook-html-result-pictures = এই ফলাফলটি HTML, তাই এখানে শুধু এর ছবিগুলো দেখানো হচ্ছে।
viewer-notebook-attachment-not-shown = এই অ্যাটাচমেন্টটি ({ $type }) এখানে দেখানো যায় না।
viewer-notebook-result-not-shown = এই ফলাফলটি ({ $type }) এখানে দেখানো যায় না।
viewer-notebook-picture-too-large = ছবিটি খুব বড়, তাই দেখানো যায় না।
viewer-notebook-picture-not-read = ছবিটি দেখানো যায়নি।
viewer-frames-play = চালান
viewer-frames-stop = থামান
viewer-frame-previous = আগের ফ্রেম
viewer-frame-next = পরের ফ্রেম

viewer-play = চালান
viewer-pause = বিরতি
viewer-sound-not-played = শব্দ চালানো যাচ্ছে না। { $why }
viewer-sound-broken = এই শব্দটি চালানো যায় না। ফাইলটি নষ্ট, অথবা ফরম্যাটটি সমর্থিত নয়।
viewer-sound-timed-out = 30 সেকেন্ডেও শব্দটি পড়া শেষ না হওয়ায় থামানো হয়েছে।
viewer-sound-reader-stopped = শব্দ পড়ার প্রসেসটি মাঝপথে থেমে গেছে।
viewer-sound-no-device = শব্দ শোনার কোনো ডিভাইস পাওয়া যায়নি।
viewer-sound-device-busy = অন্য একটি অ্যাপ শব্দের ডিভাইসটি ব্যবহার করছে।
viewer-sound-device-failed = শব্দের ডিভাইসটি ব্যবহার করা যায়নি ({ $error })।
viewer-sound-no-library = শব্দ চালানোর লাইব্রেরি (libasound.so.2) এই ডিভাইসে নেই।
viewer-archive-facts = ফাইল: { $count } · আনপ্যাক করলে { $size }
viewer-archive-cut = ফাইল অনেক বেশি, তাই শুধু 1–{ $count } নম্বর সারি দেখানো হচ্ছে।
viewer-archive-empty = এতে কোনো ফাইল নেই।
viewer-archive-password = পাসওয়ার্ড দিয়ে সুরক্ষিত, তাই খোলা যায় না।
viewer-archive-unsupported = অসমর্থিত পদ্ধতিতে কম্প্রেস করা, তাই খোলা যায় না।
viewer-archive-too-much-memory = খুলতে অনেক বেশি মেমরি লাগবে, তাই খোলা যায় না।
viewer-archive-split = এটি ভাগ করা আর্কাইভের একটি অংশ, তাই খোলা যায় না।
viewer-archive-broken = ফাইলটি খোলা যায়নি। এটি আর্কাইভ হিসেবে পড়া যায় না, হয়তো নষ্ট হয়ে গেছে।
viewer-archive-broken-file = আর্কাইভ থেকে ফাইলটি বের করা যায়নি। এটি হয়তো নষ্ট হয়ে গেছে।
viewer-archive-no-file = এটি লিংক বা এমন কিছু যার নিজের কোনো কনটেন্ট নেই, তাই খোলা যায় না।
viewer-mail-facts = অ্যাটাচমেন্ট: { $count }
viewer-mail-no-subject = (বিষয় নেই)
viewer-mail-from = প্রেরক
viewer-mail-to = প্রাপক
viewer-mail-cc = Cc
viewer-mail-date = তারিখ
viewer-mail-unnamed = অ্যাটাচমেন্ট { $number }{ $extension }
viewer-mail-no-body = এই ইমেইলে কোনো লেখা নেই।
viewer-mail-only-rtf = লেখাটি অসমর্থিত ফরম্যাটে (RTF) আছে, তাই দেখানো যায় না।
viewer-mail-sealed = লেখাটি এনক্রিপ্ট করা বা ডিজিটাল স্বাক্ষরযুক্ত (S/MIME বা PGP), তাই দেখানো যায় না।
viewer-mail-cut = লেখাটি লম্বা, তাই শুধু প্রথম 1 MB দেখানো হচ্ছে।
viewer-mail-broken = ফাইলটি খোলা যায়নি। এটি ইমেইল হিসেবে পড়া যায় না, হয়তো নষ্ট হয়ে গেছে।
viewer-mail-broken-file = ইমেইল থেকে ফাইলটি বের করা যায়নি। এটি হয়তো নষ্ট হয়ে গেছে।
viewer-mail-no-contents = এই ফাইলের কনটেন্ট ইমেইলে নেই।
viewer-mail-embedded = এটি লেখার মধ্যে বসানো ছবি বা টেবিল, তাই বের করা যায় না।
viewer-image-broken = ছবিটি দেখানো যায়নি। এটি হয়তো নষ্ট হয়ে গেছে।
viewer-image-too-large = ছবিটি খুব বড়, তাই দেখানো হচ্ছে না।
viewer-inner-save-timed-out = 10 মিনিটেও শেষ না হওয়ায় থামানো হয়েছে।
viewer-inner-save-stopped = ফাইল বের করার প্রক্রিয়া মাঝপথে থেমে গেছে।
viewer-video-press = { $name } (চালাতে চাপুন)
viewer-full-screen = পূর্ণ স্ক্রিন
viewer-full-screen-leave = পূর্ণ স্ক্রিন থেকে বেরোন
viewer-video-broken = এই ভিডিওটি চালানো যায় না। ফাইলটি নষ্ট, অথবা ফরম্যাটটি সমর্থিত নয়।
viewer-video-no-picture = এই ফাইলে কোনো ভিডিও নেই।
viewer-video-codec = এই ভিডিওটি চালানো যায় না। { $what } ভিডিও সমর্থিত নয়।
viewer-video-codec-in-webm = এই ভিডিওটি চালানো যায় না। webm ফাইলের ভেতরের { $what } ভিডিও সমর্থিত নয়।
viewer-video-h264-not-here = এই ভিডিওটি চালানো যায় না। এই OS-এ H.264 ভিডিও চালানো যায় না। অন্য অ্যাপে হয়তো খোলা যাবে।
viewer-video-h264-no-media-foundation = এই ভিডিওটি চালানো যায় না। এই Windows-এ H.264 ভিডিও চালানোর ফিচারটি (Media Foundation) নেই।
viewer-video-h264-refused = এই ভিডিওটি চালানো যায় না। macOS এই H.264 ভিডিওটি চালাতে পারে না ({ $what })।
viewer-video-timed-out = 30 সেকেন্ডেও ভিডিওটি পড়া শেষ না হওয়ায় থামানো হয়েছে।
viewer-video-reader-stopped = ভিডিও পড়ার প্রসেসটি মাঝপথে থেমে গেছে।
viewer-video-silent = শব্দ চালানো যাচ্ছে না। { $why }
viewer-video-sound-codec = শব্দ নেই। { $what } অডিও সমর্থিত নয়।
viewer-video-sound-unknown = শব্দ নেই। এই ফরম্যাটের অডিও সমর্থিত নয়।
viewer-video-sound-aac = শব্দ নেই। এই ধরনের AAC অডিও সমর্থিত নয়।
viewer-video-sound-aac-channels = শব্দ নেই। 3 বা তার বেশি চ্যানেলের AAC অডিও সমর্থিত নয়।
viewer-video-sound-not-aac = শব্দ নেই। AAC ছাড়া অন্য অডিও সমর্থিত নয়।
viewer-video-sound-opus = শব্দ নেই। এই Opus অডিওটি সমর্থিত নয়।
viewer-video-sound-opus-channels = শব্দ নেই। 3 বা তার বেশি চ্যানেলের Opus অডিও সমর্থিত নয়।
viewer-video-sound-vorbis = শব্দ নেই। এই Vorbis অডিওটি সমর্থিত নয়।
viewer-video-sound-in-webm = শব্দ নেই। Opus ও Vorbis ছাড়া অন্য অডিও সমর্থিত নয়।
viewer-part-whole = Gasho সার্ভার ফাইলটি মাঝখান থেকে পড়তে দেয়নি
viewer-part-changed = পড়ার সময় ফাইলটি বদলে গেছে
viewer-pdf-broken = ফাইলটি খোলা যায়নি। এটি PDF হিসেবে পড়া যায় না, হয়তো নষ্ট হয়ে গেছে।
viewer-pdf-locked = পাসওয়ার্ড দিয়ে সুরক্ষিত, তাই খোলা যায় না।
viewer-pdf-unknown-lock = এই PDF-এর এনক্রিপশন পদ্ধতি সমর্থিত নয়, তাই খোলা যায় না।
viewer-page-not-shown = এই পৃষ্ঠা দেখানো যায় না। { $why }
viewer-page-not-shown-zoomed = এই জুমে পৃষ্ঠাটি দেখানো যায় না। { $why }
viewer-page-timed-out = 30 সেকেন্ডেও আঁকা শেষ না হওয়ায় থামানো হয়েছে।
viewer-page-stopped = আঁকার প্রক্রিয়া মাঝপথে থেমে গেছে।
viewer-page-drawing = পৃষ্ঠা আঁকা হচ্ছে…
viewer-page-not-shown-short = আঁকা যায় না
viewer-page-drawing-short = আঁকা হচ্ছে…
viewer-word-broken = ফাইলটি খোলা যায়নি। এটি Word ফাইল হিসেবে পড়া যায় না, হয়তো নষ্ট বা অন্য ফরম্যাটের।
viewer-word-no-text = ফাইলটি খোলা যায়নি। কোনো লেখা পড়া যাচ্ছে না। ফাইলটি হয়তো নষ্ট, বা এতে শুধু ছবি আছে।
viewer-word-95 = ফাইলটি খোলা যায়নি। Word 95-এ জাপানি ও আরও কিছু ভাষায় তৈরি ফাইলের লেখা পড়া যায় না।
viewer-word-doc-note = এটি পুরোনো ফরম্যাটের Word ফাইল, তাই শুধু মূল লেখা ও টেবিল দেখানো হচ্ছে। আসল ফাইলটি দেখতে আলাদা।
viewer-powerpoint-broken = ফাইলটি খোলা যায়নি। এটি PowerPoint ফাইল হিসেবে পড়া যায় না, হয়তো নষ্ট বা অন্য ফরম্যাটের।
viewer-powerpoint-empty = এই ফাইলে কোনো স্লাইড নেই।
viewer-powerpoint-ppt-note = এটি পুরোনো ফরম্যাটের PowerPoint ফাইল, তাই শুধু স্লাইডের লেখা দেখানো হচ্ছে। আসল ফাইলটি দেখতে আলাদা।
viewer-chart-not-shown = এই চার্টটি দেখানো যাচ্ছে না।
viewer-chart-title = চার্টের শিরোনাম
viewer-chart-axis-title = অক্ষের শিরোনাম
viewer-chart-series = সিরিজ { $number }
viewer-chart-hundreds = শত
viewer-chart-thousands = হাজার
viewer-chart-ten-thousands = দশ হাজার
viewer-chart-hundred-thousands = লক্ষ
viewer-chart-millions = মিলিয়ন
viewer-chart-ten-millions = কোটি
viewer-chart-hundred-millions = দশ কোটি
viewer-chart-billions = বিলিয়ন
viewer-chart-trillions = ট্রিলিয়ন
viewer-zoom = জুম
viewer-zoom-in = বড় করুন
viewer-zoom-out = ছোট করুন
viewer-zoom-width = প্রস্থে মানান
viewer-zoom-width-tip = পৃষ্ঠার প্রস্থ ফ্রেমের প্রস্থের সমান করুন
viewer-zoom-whole = পুরো স্লাইড
viewer-zoom-whole-tip = পুরো স্লাইড ফ্রেমে ধরিয়ে দিন
viewer-slide-previous = আগের স্লাইড
viewer-slide-next = পরের স্লাইড
viewer-excel-locked = পাসওয়ার্ড বা অন্য কিছু দিয়ে সুরক্ষিত, তাই খোলা যায় না।
viewer-excel-broken = ফাইলটি খোলা যায়নি। এটি নষ্ট, অথবা Excel ফাইল নয়।
viewer-excel-too-wide = ব্যবহৃত সেলের পরিসর খুব বড়, তাই দেখানো যায় না। “অন্য অ্যাপে খুলুন” চেপে Excel বা এমন কোনো অ্যাপে খুলুন।
viewer-sheet-empty = এই শিটে দেখানোর মতো কোনো সেল নেই।
viewer-sheet-not-read = এই শিট পড়া যায়নি। “অন্য অ্যাপে খুলুন” চেপে খুলুন।
viewer-sheet-timed-out = 30 সেকেন্ডেও এই শিট পড়া শেষ না হওয়ায় থামানো হয়েছে। “অন্য অ্যাপে খুলুন” চেপে খুলুন।
viewer-table-cut = টেবিলটি বড়, তাই শুধু 1–{ $count } নম্বর সারি দেখানো হচ্ছে।
viewer-table-cut-in-row = টেবিলটি বড়, তাই শুধু 1–{ $count } নম্বর সারি দেখানো হচ্ছে, শেষ সারিটি আংশিক।
viewer-table-cell = সারি { $row } · { $column }

viewer-database-not-sqlite = ফাইলটি খোলা যায়নি। এটি এনক্রিপ্ট করা, অথবা SQLite ডেটাবেস নয়।
viewer-database-broken = ফাইলটি খোলা যায়নি। এটি নষ্ট, তাই পড়া যাচ্ছে না।
viewer-database-no-tables = এই ডেটাবেসে কোনো টেবিল নেই।
viewer-database-table-unread = এই টেবিলের সারিগুলো পড়া যায়নি।
viewer-database-wal = এই ডেটাবেসটি WAL মোডে আছে। সদ্য লেখা সারি হয়তো এখনও দেখা যাবে না।
viewer-database-rows = { $count ->
    [one] { $count } টি সারি
   *[other] { $count } টি সারি
}
viewer-database-rows-or-more = { $count ->
    [one] { $count }+ টি সারি
   *[other] { $count }+ টি সারি
}
viewer-database-rows-cut = কিছু সারিতে বড় মান থাকায় সেগুলো দেখানো হয়নি।
viewer-database-rows-unread = কিছু সারি পড়া যায়নি।
viewer-database-cell-unread = পড়া যাচ্ছে না
viewer-database-cell-text = টেক্সট, { $size }
viewer-database-cell-binary = বাইনারি, { $size }
