# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = शुरू करें
setup-method = सेटअप का तरीका
setup-method-note = सर्वर सेटअप कभी भी किया जा सकता है।
setup-quick = त्वरित सेटअप
setup-quick-note-mac = इस Mac पर Gasho सेटअप करता है।
setup-quick-note-pc = इस PC पर Gasho सेटअप करता है।
setup-servers = सर्वर सेटअप
setup-servers-note = SSH से आपके सर्वर से कनेक्ट करके उन पर Gasho सेटअप करता है।
setup-have-server = पहले से Gasho सर्वर है?
setup-daemon-stopped = Daemon बंद है
setup-daemon-not-ready = Daemon तैयार नहीं हो सका।
setup-back = सेटअप पर वापस जाएँ

## The machines

setup-step-machines = मशीनें
setup-step-software = अन्य सॉफ़्टवेयर
setup-machines-title = एजेंट चलाने वाली मशीनें
setup-machines-note = जिन मशीनों पर एजेंट काम करेंगे, उन्हें SSH से जोड़ें।
setup-machines-none = पहले कनेक्ट की गई कोई मशीन नहीं मिली।
setup-machine-add = मशीन जोड़ें
setup-os-unknown = OS अज्ञात
setup-connecting = कनेक्ट हो रहा है
setup-ssh-unreachable = { $host } से कनेक्ट नहीं हो पा रहा है। पता जाँचें और देखें कि वहाँ SSH सर्वर चल रहा है या नहीं।
setup-next = आगे बढ़ें

## Adding a machine

setup-add-title = मशीन जोड़ें
setup-add-name = दिखने वाला नाम
setup-add-host = होस्ट नेम
setup-add-more = एडवांस सेटिंग
setup-add-port = पोर्ट (वैकल्पिक)
setup-add = जोड़ें
setup-add-required = दिखने वाला नाम और होस्ट नेम डालें।
setup-port-invalid = 1 से 65535 तक का पोर्ट नंबर डालें।
setup-add-already = { $host } को पहले ही जोड़ा जा चुका है।

## Editing how a machine is connected to

setup-edit = कनेक्शन बदलें
setup-edit-user = यूज़रनेम
setup-edit-address = मशीन का पता
setup-edit-port = पोर्ट
setup-edit-rejoins = सेव करने पर नई जानकारी से फिर से कनेक्ट किया जाएगा।
setup-edit-required = यूज़रनेम और मशीन का पता डालें।
setup-edit-listed = { $host } पहले से सूची में है।

## Connecting to a machine

setup-connect-title = मशीन से कनेक्ट करें
setup-ssh-going = SSH से कनेक्ट हो रहा है…
setup-trust = इस मशीन से पहली बार कनेक्ट किया जा रहा है। इसका फ़िंगरप्रिंट जाँचें। कनेक्ट करना जारी रखें?
setup-trust-yes = हाँ
setup-trust-no = नहीं
setup-checking = जाँच हो रही है
setup-print-write = फ़िंगरप्रिंट डालें
setup-print-label = मशीन पर देखा गया फ़िंगरप्रिंट
setup-print-match = मिलाकर कनेक्ट करें
setup-print-required = फ़िंगरप्रिंट डालें।
setup-print-differs = फ़िंगरप्रिंट मेल नहीं खाते।
setup-password = पासवर्ड
setup-connect = कनेक्ट करें
setup-password-required = पासवर्ड डालें।
setup-password-wrong = पासवर्ड गलत है। इसे दोबारा डालें।
setup-refused = SSH कुंजी से कनेक्ट नहीं हो सका और यह मशीन पासवर्ड से कनेक्ट करने की अनुमति नहीं देती।
setup-refused-mac = इस Mac की पब्लिक कुंजी मशीन पर रजिस्टर करें, फिर दोबारा कनेक्ट करें।
setup-refused-pc = इस PC की पब्लिक कुंजी मशीन पर रजिस्टर करें, फिर दोबारा कनेक्ट करें।

## What is to be installed, before it is

setup-confirm-title = इंस्टॉल की पुष्टि
setup-confirm-daemon = Daemon इंस्टॉल करने के लिए मशीनें
setup-confirm-daemon-note = Daemon लगातार चलने वाला ऐप है, जिससे Gasho एजेंट को कंट्रोल करता है।
setup-confirm-windows = Windows मशीनों पर SSH से Daemon इंस्टॉल नहीं किया जा सकता।
setup-relay = रिले सर्वर
setup-relay-note = Gasho को एक रिले सर्वर चाहिए, जो सभी Daemon को आपस में जोड़ता है।
setup-relay-windows = Windows मशीन पर रिले सर्वर आपको खुद इंस्टॉल करना होता है। चुनी गई मशीन पर यह फ़ाइल खोलें। दूसरी मशीनें जुड़ सकें, इसके लिए उस मशीन के Windows फ़ायरवॉल में TCP पोर्ट 7742 की अनुमति दें।
setup-relay-windows-off = { $machine } पर रिले सर्वर नहीं चल रहा है। डाउनलोड की गई फ़ाइल उस मशीन पर खोलें, फिर दोबारा कोशिश करें।
setup-relay-best = सुझाया गया
setup-relay-find = मशीन खोजें
setup-relay-none = कोई मशीन नहीं मिली।
setup-install = इंस्टॉल करें
setup-terminal-run = { $machine } के टर्मिनल में यह कमांड चलाएँ।

## The agents, Git and the GitHub CLI

setup-software-title = अन्य सॉफ़्टवेयर इंस्टॉल करें
setup-software-none = Claude Code, Codex, Antigravity और Qwen Code में से कम से कम एक ज़रूरी है।
setup-install-all = सभी पर इंस्टॉल करें
setup-login = लॉग इन करें
setup-git-set = सेट करें
setup-choose-machine = { $product } के लिए मशीन चुनें
setup-do-install = { $machine } पर इंस्टॉल करें
setup-do-login = { $machine } पर लॉग इन करें
setup-do-git = { $machine } पर सेट करें
setup-waiting = इंतज़ार
setup-installing = इंस्टॉल हो रहा है
setup-failed = नाकाम
setup-logged-in = लॉग इन है
setup-git-done = सेट है
setup-optional = वैकल्पिक
setup-left = { $count ->
    [one] { $count } मशीन बाकी
   *[other] { $count } मशीनें बाकी
}
setup-installing-on = { $machines } पर इंस्टॉल हो रहा है
setup-core-installing = रिले सर्वर और Daemon इंस्टॉल हो रहे हैं
setup-not-installed = { $machine } पर इंस्टॉल नहीं हो सका: { $product }
setup-relay-unreachable = { $host } से कनेक्ट नहीं हो पा रहा है। पता जाँचें और देखें कि रिले सर्वर चल रहा है या नहीं।
setup-relay-shut-out = { $host } का रिले सर्वर Tailscale से कनेक्शन स्वीकार नहीं करता। उस मशीन की ~/.config/gasho/hub.env में GASHO_ALLOW_NETS=lan,tailscale लिखें और gasho-hub को रीस्टार्ट करें।
setup-relay-another = { $server } चुना गया रिले सर्वर नहीं है। पता जाँचें।
setup-daemon-left = { $machine } पर Daemon का रजिस्ट्रेशन हटाया नहीं जा सका। वहाँ टर्मिनल में Daemon को रोकें।
setup-open = Gasho खोलें
setup-quick-title-mac = इस Mac पर Gasho
setup-quick-title-pc = इस PC पर Gasho
setup-quick-installing-mac = इस Mac पर इंस्टॉल हो रहा है
setup-quick-installing-pc = इस PC पर इंस्टॉल हो रहा है
setup-quick-agent = एजेंट इंस्टॉल करें
setup-quick-failed = { $count ->
    [one] { $count } आइटम इंस्टॉल नहीं हो सका
   *[other] { $count } आइटम इंस्टॉल नहीं हो सके
}

## The terms agreed to before a product is installed

setup-terms-title = { $product } इंस्टॉल करें
setup-terms-note = इंस्टॉल करने का मतलब है कि आप इन शर्तों से सहमत हैं।
setup-terms-on = यहाँ इंस्टॉल होगा: { $machines }
setup-terms-use = इस्तेमाल की शर्तें
setup-terms-commercial = व्यावसायिक शर्तें
setup-terms-consumer = उपभोक्ता शर्तें
setup-terms-open = { $terms } खोलें ({ $maker })
setup-agree = सहमत होकर इंस्टॉल करें

## Logging in, and Git

setup-login-title = { $machine } पर { $product } में लॉग इन करें
setup-quick-login = { $product } में लॉग इन करें
setup-login-next = इसके बाद { $machines } पर लॉग इन करना होगा।
setup-git-title = Git सेट करें
setup-git-note = यह नाम और ईमेल पता आपके कमिट में दर्ज होता है।
setup-git-on = मशीनें: { $machines }
setup-git-name = नाम
setup-git-email = ईमेल पता
setup-git-required = नाम और ईमेल पता डालें।
setup-git-email-invalid = ईमेल पते का फ़ॉर्मैट जाँचें।

## The server the person has already

setup-hub-title = रिले सर्वर से कनेक्ट करें
setup-hub-address = रिले सर्वर का पता
setup-hub-required = रिले सर्वर का पता डालें।
setup-hub-invalid = पते का फ़ॉर्मैट जाँचें।
