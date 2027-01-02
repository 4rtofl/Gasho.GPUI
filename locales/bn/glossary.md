<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：ベンガル語

[用語集](../glossary.md)の語の、ベンガル語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は আপনি で呼ぶ。ボタン・メニューは「করুন・দিন」の形（কপি করুন、সেভ করুন）で、文の終わりの । は付けない。文は । で終える
- 広く使われる英語由来の語は、ベンガル文字で書く（সেশন、ফোল্ডার、টার্মিনাল）。訳さない語（worktree・PR・Effort・製品名・コマンド）はラテン文字のまま書く
- ラテン文字の語と差し込みに語尾を付けるときは、ハイフンでつなぐ。差し込みは、どんな値でも正しくなるように -এর・-এ・-কে だけを使う（{ $name }-এর）。Gasho は Gasho-র・Gasho-তে、worktree は worktree-র・worktree-তে、Codex など子音で終わる名前は -এর・-এ
- 数は 0–9 で書き、数えるものには টি を付ける（{ $count }টি সেশন）。分・時間・日には付けない（{ $count } মিনিট）。[one] と *[other] は同じ文になるので、分けずに 1 つだけ書く
- 引用符は “ ”。区切りの「a · b」は · の前後に空白、範囲は 1–5 と詰める
- 失敗は「… যায়নি।」（সেভ করা যায়নি।）、できないことは「… যায় না। / যাচ্ছে না।」、進行中は「… হচ্ছে…」、済んだことは「… হয়েছে।」
- エージェントの答え（reply）は জবাব、利用者が質問に答えること（answer）は উত্তর。状態（state）は অবস্থা、置き場所（location）は অবস্থান
- 設定のオン・オフは চালু・বন্ধ、プラグインの有効・無効は সক্রিয়・নিষ্ক্রিয়
- 日付は「6 ডিসে, 2026」の順。時刻や日付のあとの「に」は -এ（{ $time }-এ）
- য়・ড়・ঢ় は、NFC の形（基本の字＋ ়）でそろえる

## 用語

| 英語 | ベンガル語 | 注 |
| --- | --- | --- |
| working server | ওয়ার্কিং সার্ভার | Gasho সার্ভার と必ず区別する |
| Gasho server | Gasho সার্ভার | |
| device | ডিভাইস | 機械そのもの（machine）は মেশিন |
| terminal | টার্মিনাল | |
| register this device | এই ডিভাইস নিবন্ধন করুন | |
| registration code | নিবন্ধন কোড | |
| unregister | নিবন্ধন বাতিল করুন | |
| update | আপডেট করুন | |
| revert | আগের ভার্সনে ফেরান | 版を言うときは { $version }-এ ফেরান |
| offline | অফলাইন | 文の中では「অফলাইনে আছে」 |
| repository | রিপোজিটরি | |
| add a repository | রিপোজিটরি যোগ করুন | |
| remove | সরান | মুছুন と使い分ける |
| delete | মুছুন | |
| worktree | worktree | 語尾は worktree-র・worktree-তে。複数の形は作らない |
| branch | ব্রাঞ্চ | |
| folder | ফোল্ডার | |
| viewer | ভিউয়ার | |
| trust | বিশ্বাস করুন | 信頼しているフォルダーは বিশ্বস্ত ফোল্ডার |
| heading | শিরোনাম | |
| your own statuses | নিজের স্ট্যাটাস | 分け方の名前。文の中では “নিজের স্ট্যাটাস” |
| location | অবস্থান | |
| session | সেশন | |
| start | শুরু করুন | |
| reopen | আবার খুলুন | |
| pause | পজ করুন | |
| resume | আবার চালু করুন | Resuming は আবার চালু হচ্ছে |
| fork | ফর্ক করুন | 名詞は ফর্ক |
| conversation | কথোপকথন | চ্যাট（Just Chat）と区別する |
| past conversations | আগের কথোপকথন | |
| chat | চ্যাট | |
| prompt | প্রম্পট | |
| message | মেসেজ | |
| reply | জবাব | 利用者の答え（answer）は উত্তর |
| turn | টার্ন | 「টার্ন 3」と番号を後ろに置く |
| message box | মেসেজ বক্স | |
| attachment | অ্যাটাচমেন্ট | |
| attach | অ্যাটাচ করুন | |
| schedule | শিডিউল করুন | |
| agent | এজেন্ট | |
| subagent | সাবএজেন্ট | |
| tool | টুল | |
| tool call | টুল কল | |
| skill | স্কিল | |
| message along the way | মাঝের মেসেজ | |
| steps | ধাপ | |
| running in the background | ব্যাকগ্রাউন্ডে চলছে | |
| the official app | অফিশিয়াল অ্যাপ | |
| waiting for you | আপনার অপেক্ষায় | 狭い所では অপেক্ষায় |
| ready for input | ইনপুটের জন্য তৈরি | |
| working | কাজ চলছে | 待機中（idle）は কাজ নেই |
| done | সম্পন্ন | |
| unknown | অজানা | |
| permission request | অনুমতির অনুরোধ | |
| allow | অনুমতি দিন | |
| deny | প্রত্যাখ্যান করুন | |
| question | প্রশ্ন | |
| plan | পরিকল্পনা | 料金のプランは প্ল্যান |
| approve | অনুমোদন করুন | |
| view | দেখা | ボタンや命令の形は দেখুন |
| control | নিয়ন্ত্রণ | |
| interrupted | থামানো হয়েছে | pause（পজ）と区別する |
| account | অ্যাকাউন্ট | |
| log in | লগ ইন করুন | 名詞は লগইন |
| log out | লগ আউট করুন | 名詞は লগআউট |
| usage | ব্যবহার | |
| limit | সীমা | 使用量の上限は ব্যবহারের সীমা、週の上限は সাপ্তাহিক সীমা |
| model | মডেল | |
| API connection | API সংযোগ | |
| Home | হোম | |
| Settings | সেটিংস | |
| Devices | ডিভাইস | |
| Plugins | প্লাগইন | |
| sidebar | সাইডবার | |
| footer | ফুটার | |
| tab | ট্যাব | |
| notification | বিজ্ঞপ্তি | |
| log | লগ | |
| plugin | প্লাগইন | |
| automation | অটোমেশন | |
| draft | খসড়া | |
| paused | পজ করা | |
| install | ইনস্টল করুন | |
| remove（プラグイン） | সরান | |
| enable | সক্রিয় করুন | |
| disable | নিষ্ক্রিয় করুন | |
| More tools | আরও টুল | |
| default | ডিফল্ট | Reset to default は ডিফল্টে ফেরান |
| filter | ফিল্টার করুন | |
| sort | সাজান | 手で並べ替える（reorder）は ক্রম বদলান |
| pin | পিন করুন | |
| unpin | আনপিন করুন | |
| Cancel | বাতিল করুন | やめる（Never mind）は থাক |
| Undo | আগের অবস্থায় ফেরান | |
| Copy | কপি করুন | |
| Send | পাঠান | |
| orchestration | অর্কেস্ট্রেশন | |
| orchestrator | অর্কেস্ট্রেটর | |
| role | ভূমিকা | |
| candidate | বিকল্প | |
| hand over | হস্তান্তর করুন | 見出しは অর্কেস্ট্রেটরের দায়িত্ব হস্তান্তর。作業を任せる（কাজ দেওয়া）と使い分ける |
| built-in | বিল্ট-ইন | 「組込の既定」は বিল্ট-ইন ডিফল্ট |
