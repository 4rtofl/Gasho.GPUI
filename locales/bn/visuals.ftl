# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } সেকেন্ড
visuals-minutes-seconds = { $minutes } মিনিট { $seconds } সেকেন্ড
visuals-minutes = { $minutes } মিনিট
visuals-hours-minutes = { $hours } ঘণ্টা { $minutes } মিনিট
visuals-hours = { $hours } ঘণ্টা

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = টেবিল দেখান
visuals-hide-table = টেবিল লুকান
visuals-copy-json = JSON কপি করুন
visuals-json-copied = কপি হয়েছে
visuals-source = উৎস:{ " " }
visuals-being-made = চার্ট তৈরি হচ্ছে…
visuals-being-made-named = চার্ট তৈরি হচ্ছে… ({ $name })
visuals-not-drawn = চার্ট আঁকা যায়নি
visuals-not-drawn-named = চার্ট আঁকা যায়নি ({ $name })
visuals-more-reasons = আরও { $count }টি
visuals-show-block = মূল ব্লকটি দেখান

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = কোনো ডেটা নেই
visuals-too-little-data = যথেষ্ট ডেটা নেই
visuals-total = মোট
visuals-unit = টি
visuals-trend = প্রবণতা
visuals-traffic = ট্রাফিক
visuals-earnings = আয়
visuals-last-range = সর্বশেষ{ " " }
visuals-share-of-total = মোটের { $share }
visuals-point = বিন্দু { $number }
visuals-nth = বিন্দু { $number }
visuals-since-previous-period = আগের সময়কালের তুলনায়
visuals-item = আইটেম
visuals-value = মান
visuals-previous-value = আগের মান
visuals-period = সময়কাল
visuals-share = অংশ
visuals-date = তারিখ
visuals-interval = সময়
visuals-stage = ধাপ
visuals-count = সংখ্যা
visuals-of-previous-stage = আগের ধাপের তুলনায়
visuals-of-first-stage = প্রথম ধাপের তুলনায়
visuals-revenue-source = উৎস
visuals-amount = পরিমাণ
visuals-since-previous = আগের তুলনায়
visuals-open = ওপেন
visuals-high = হাই
visuals-low = লো
visuals-close = ক্লোজ
visuals-volume = ভলিউম
visuals-conversion = মোট কনভার্সন
visuals-biggest-drop = সবচেয়ে বেশি কমেছে:{ " " }
visuals-to-next-stage = পরের ধাপে

## A chart of the prices of a stock

visuals-candles-no-price = ডেটা নেই
visuals-candles-as-of = { $date } পর্যন্ত
visuals-candles-volume = { " " }· ভলিউম { $volume }
visuals-candles-waiting = ডেটার জন্য অপেক্ষা করা হচ্ছে
visuals-candles-no-readout = OHLCV ডেটা নেই
visuals-candles-loading = ডেটা লোড হচ্ছে…
visuals-candles-error = চার্ট আঁকা যাচ্ছে না
visuals-candles-all = সব
visuals-candles-zoom = জুম করতে স্ক্রল করুন
visuals-candles-pan = সরাতে টেনে আনুন
visuals-candles-reset = রিসেট করতে ডাবল-ক্লিক করুন
visuals-candles-reset-zoom = জুম রিসেট করুন

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = মোট { $total }
visuals-table-range = টেবিলে “{ $range }” সময়কাল দেখানো হচ্ছে (অন্যগুলো: { $others })
visuals-table-latest = { $count }টি বিন্দুর মধ্যে শুধু সর্বশেষ { $shown }টি
visuals-table-range-latest = টেবিলে “{ $range }” সময়কাল দেখানো হচ্ছে (অন্যগুলো: { $others }), { $count }টি বিন্দুর মধ্যে শুধু সর্বশেষ { $shown }টি
visuals-table-days = { $from } – { $to }: মোট { $total }, সক্রিয় ছিল { $count } দিন (টেবিলে সবচেয়ে বেশি মানের { $top } দিন দেখানো হচ্ছে)
visuals-table-tab = টেবিলে “{ $range }” দেখানো হচ্ছে
visuals-table-earnings = { $period }: মোট { $total }
visuals-table-earnings-previous = { $period }: মোট { $total } (আগের সময়কাল: { $previous })
visuals-table-bars = টেবিলে { $count }টি বারের মধ্যে সর্বশেষ { $shown }টি দেখানো হচ্ছে

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = সারি খুঁজুন…
visuals-rows-count = { $count }টি সারি
visuals-rows-selected = { $count }টি বাছা হয়েছে
visuals-rows-clear-selection = বাছাই তুলে নিন
visuals-rows-default-order = সাজান: ডিফল্ট ক্রম
visuals-rows-sort-by = সাজান: { $column }
visuals-rows-no-results = কিছু পাওয়া যায়নি
visuals-rows-empty = এখানে এখনও কিছু নেই।
visuals-rows-no-matches = কোনো সারি “{ $query }”-এর সঙ্গে মেলেনি।
visuals-rows-clear-search = সার্চ মুছুন
visuals-rows-showing = { $total }টির মধ্যে { $shown }টি দেখানো হচ্ছে
visuals-rows-show-more = আরও { $count }টি দেখান

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = একটি স্ট্রিং দরকার।
visuals-check-text = এমন স্ট্রিং হতে হবে যা খালি নয়।
visuals-check-number-missing = একটি সংখ্যা দরকার।
visuals-check-number = সংখ্যা হতে হবে।
visuals-check-number-quoted = সংখ্যাটি স্ট্রিং হিসেবে লেখা হয়েছে। উদ্ধৃতি চিহ্ন সরান।
visuals-check-number-from-zero = 0 বা তার বেশি সংখ্যা হতে হবে।
visuals-check-amount = 0 বা তার বেশি হতে হবে।
visuals-check-negative = ঋণাত্মক মান থাকা যাবে না।
visuals-check-text-or-number = স্ট্রিং বা সংখ্যা হতে হবে।
visuals-check-flag = true বা false হতে হবে।
visuals-check-list-missing = একটি অ্যারে দরকার।
visuals-check-list = অ্যারে হতে হবে।
visuals-check-list-short = কমপক্ষে { $count }টি আইটেম দরকার।
visuals-check-numbers = সংখ্যার অ্যারে হতে হবে।
visuals-check-texts = স্ট্রিংয়ের অ্যারে হতে হবে।
visuals-check-object = অবজেক্ট হতে হবে।
visuals-check-shape = { $shape } হিসেবে লিখতে হবে।
visuals-check-one-of = এগুলোর একটি হতে হবে: { $values }।
visuals-check-unit = সর্বোচ্চ 8 অক্ষরের স্ট্রিং হতে হবে।
visuals-check-currency = তিন অক্ষরের ISO 4217 কোড হতে হবে, যেমন JPY বা USD।
visuals-check-currency-unused = style-এর মান currency নয়, তাই মুদ্রাটি ব্যবহার হয় না।
visuals-check-digits = 0–6-এর মধ্যে পূর্ণসংখ্যা হতে হবে।
visuals-check-sorted = তারিখ অনুযায়ী সাজানো হয়েছে।
visuals-check-same-date = { $count }টি তারিখ একাধিকবার ছিল, তাই পরেরটি রাখা হয়েছে।
visuals-check-trend-short = { $count }টির কম সংখ্যা আছে, তাই ছোট রেখাটি আঁকা হয় না।
visuals-check-trend-labels = trend-এ যতগুলো আইটেম আছে, এখানেও ততগুলো থাকতে হবে।
visuals-check-trend-missing = প্রবণতার জন্য সংখ্যার একটি অ্যারে দরকার।
visuals-check-bad-metric = “{ $name }” এমন মেট্রিক মনে হচ্ছে যা বাড়লে খারাপ। তেমন হলে "goodWhen": "down" সেট করুন।
visuals-check-bad-amount = “{ $name }” এমন পরিমাণ মনে হচ্ছে যা বাড়লে খারাপ। তেমন হলে "goodWhen": "down" সেট করুন।
visuals-check-bad-money = “{ $name }” এমন টাকার অঙ্ক মনে হচ্ছে যা বাড়লে খারাপ। তেমন হলে "goodWhen": "down" সেট করুন।
visuals-check-too-many = সর্বোচ্চ 8টি থাকতে পারে, যাতে কোনো রং দুবার ব্যবহার না হয়। ছোটগুলো একসঙ্গে “অন্যান্য” হিসেবে রাখুন।
visuals-check-many-stats = { $count }টি আছে। 5টি বা তার বেশি হলে টেবিলে পড়া সহজ।
visuals-check-many-series = 5টির বেশি সিরিজ হলে রং দেখে আলাদা করা কঠিন।
visuals-check-many-channels = 5টির বেশি উৎস হলে রং দেখে আলাদা করা কঠিন।
visuals-check-many-bars = { $count }টি আইটেম আছে। 24টির বেশি হলে চার্টের নিচের কিছু লেবেল বাদ পড়ে।
visuals-check-many-slices = { $count }টি আইটেম আছে। 6টি বা তার বেশি হলে কোণ দেখে আলাদা করা কঠিন, তাই bar-chart বেশি ভালো হবে।
visuals-check-many-ranges = 5টি বা তার বেশি সময়কালের বাটন সরু স্ক্রিনে আঁটে না।
visuals-check-many-points = { $count }টি বিন্দু আছে। সর্বোচ্চ { $most }টি থাকতে পারে।
visuals-check-key-twice = “{ $key }” কী-টি দুবার ব্যবহার হয়েছে।
visuals-check-no-value = কোনো মান নেই, তাই 0 হিসেবে আঁকা হয়।
visuals-check-no-series = এই কী series-এ নেই, তাই আঁকা হয় না।
visuals-check-negative-bars = { $count }টি ঋণাত্মক মান আছে। বার চার্টে এগুলো 0 হিসেবে আঁকা হয়, তাই বাড়া-কমা লেখায় বা টেবিলে দেখান।
visuals-check-negative-as-zero = ঋণাত্মক মান 0 হিসেবে আঁকা হয়।
visuals-check-one-slice = মাত্র 1টি আইটেম আছে। অংশ দেখাতে হলে বাকিটুকুকেও একটি আইটেম করুন।
visuals-check-total-zero = মোট 0, তাই আঁকা যায় না।
visuals-check-more-than-before = এটি আগের ধাপের ({ $stage }) চেয়ে বেশি, তাই হারানো অংশ ঋণাত্মক হয়। প্রতিটি ধাপে না কমলে bar-chart বেশি ভালো হবে।
visuals-check-ranges = { "{" } "<সময়কাল>": [{ "{" } "date", "value" { "}" }] { "}" } হিসেবে লিখতে হবে।
visuals-check-no-range = “{ $range }” ranges-এ নেই, তাই প্রথম সময়কালটি দেখানো হয়।
visuals-check-point = { "{" } "label", "values": { "{" } "<id>": সংখ্যা { "}" } { "}" } হিসেবে লিখতে হবে।
visuals-check-heatmap-unit = কী গোনা হচ্ছে তা unit-এ লিখলে টুলটিপ পড়া সহজ হয়, যেমন “কমিট” বা “সেশন”।
visuals-check-heatmap-long = শুধু সর্বশেষ 53 সপ্তাহ আঁকা হয়।
visuals-check-heatmap-short = 2 সপ্তাহের কম সময়ে কোনো প্যাটার্ন বোঝা যায় না। bar-chart বেশি ভালো হবে।
visuals-check-candle = হাই-এর মান ওপেন বা ক্লোজের চেয়ে কম, অথবা লো-এর মান এগুলোর কোনোটির চেয়ে বেশি।
visuals-check-more-candles = আরও { $count }টি বারের দামেও অমিল আছে।
visuals-check-many-columns = সর্বোচ্চ { $count }টি কলাম থাকতে পারে।
visuals-check-many-rows = সর্বোচ্চ { $count }টি সারি থাকতে পারে।
visuals-check-many-cells = { $count }টি সেল আছে। সর্বোচ্চ { $most }টি থাকতে পারে।
visuals-check-format-unused = এটি number বা sparkline কলাম নয়, তাই format ব্যবহার হয় না।
visuals-check-good-when-unused = এটি delta কলাম নয়, তাই goodWhen ব্যবহার হয় না।
visuals-check-no-column = এই কী columns-এ নেই, তাই দেখানো হয় না।
visuals-check-no-sort-column = “{ $key }” columns-এ নেই, তাই সারিগুলো সাজানো হয় না।
visuals-check-sort-sparkline = sparkline কলাম দিয়ে সাজানো যায় না।
visuals-check-json-too-large = JSON-টি { $size } KB-এর বেশি। বিন্দু কমান বা একসঙ্গে গ্রুপ করুন।
visuals-check-json = JSON হিসেবে পড়া যাচ্ছে না: { $error }
visuals-check-json-trailing-comma = JSON হিসেবে পড়া যাচ্ছে না। শেষ আইটেমের পরের “,” সরান।
visuals-check-json-comment = JSON হিসেবে পড়া যাচ্ছে না। JSON-এ কমেন্ট থাকতে পারে না।
visuals-check-json-object = একটি JSON অবজেক্ট ({ "{" } … { "}" }) হতে হবে।
visuals-check-no-component = কম্পোনেন্টের নাম দরকার ({ $names })।
visuals-check-unknown-component = “{ $component }” নামে কোনো কম্পোনেন্ট নেই ({ $names })।
visuals-check-live-line-chart = { $component }: জবাবে ব্যবহার করা যায় না, কারণ এর জন্য ক্রমাগত ডেটা পাঠায় এমন উৎস দরকার (ধাপ 3-এ আলাদাভাবে ডিজাইন হবে)। আগের ডেটার জন্য interactive-area-chart ব্যবহার করুন।
visuals-check-pull-to-refresh = { $component }: এটি টেনে রিফ্রেশ করার জন্য, ডেটা দেখানোর জন্য নয়।
visuals-check-version = ফরম্যাটের ভার্সন 1।
visuals-check-title = শিরোনাম (title) থাকলে লেখা না পড়েই বোঝা যায় চার্টটি কী দেখাচ্ছে।
visuals-check-source = সংখ্যাগুলোর উৎস (source) দেওয়া থাকলে পাঠকেরা যাচাই করতে পারেন।
visuals-check-key-unused = এই কম্পোনেন্ট এটি ব্যবহার করে না, তাই উপেক্ষা করা হয়।
