# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = เริ่ม
setup-method = วิธีเซ็ตอัป
setup-method-note = เซ็ตอัปเซิร์ฟเวอร์ได้ทุกเมื่อ
setup-quick = เซ็ตอัปด่วน
setup-quick-note-mac = เซ็ตอัป Gasho บน Mac นี้
setup-quick-note-pc = เซ็ตอัป Gasho บน PC นี้
setup-servers = เซ็ตอัปเซิร์ฟเวอร์
setup-servers-note = เชื่อมต่อกับเซิร์ฟเวอร์ผ่าน SSH แล้วเซ็ตอัป Gasho
setup-have-server = มีเซิร์ฟเวอร์ Gasho อยู่แล้วใช่ไหม
setup-daemon-stopped = Daemon ไม่ได้ทำงานอยู่
setup-daemon-not-ready = เตรียม Daemon ไม่ได้
setup-back = กลับไปเซ็ตอัป

## The machines

setup-step-machines = เครื่อง
setup-step-software = ซอฟต์แวร์เสริม
setup-machines-title = เครื่องที่ใช้รันเอเจนต์
setup-machines-note = เพิ่มเครื่องที่จะเป็นพื้นที่ทำงานของเอเจนต์ ผ่านการเชื่อมต่อ SSH
setup-machines-none = ไม่พบเครื่องที่เคยเชื่อมต่อ
setup-machine-add = เพิ่มเครื่อง
setup-os-unknown = ไม่ทราบ OS
setup-connecting = กำลังเชื่อมต่อ
setup-ssh-unreachable = เชื่อมต่อกับ { $host } ไม่ได้ โปรดตรวจสอบที่อยู่ และดูว่าเซิร์ฟเวอร์ SSH ทำงานอยู่หรือไม่
setup-next = ถัดไป

## Adding a machine

setup-add-title = เพิ่มเครื่อง
setup-add-name = ชื่อที่แสดง
setup-add-host = ชื่อโฮสต์
setup-add-more = การตั้งค่าขั้นสูง
setup-add-port = พอร์ต (ไม่บังคับ)
setup-add = เพิ่ม
setup-add-required = โปรดป้อนชื่อที่แสดงและชื่อโฮสต์
setup-port-invalid = โปรดป้อนพอร์ตเป็นตัวเลขตั้งแต่ 1 ถึง 65535
setup-add-already = เพิ่ม { $host } ไว้แล้ว

## Editing how a machine is connected to

setup-edit = แก้ไขการเชื่อมต่อ
setup-edit-user = ชื่อผู้ใช้
setup-edit-address = ที่อยู่ของเครื่อง
setup-edit-port = พอร์ต
setup-edit-rejoins = เมื่อบันทึก ระบบจะเชื่อมต่อใหม่ด้วยข้อมูลใหม่
setup-edit-required = โปรดป้อนชื่อผู้ใช้และที่อยู่ของเครื่อง
setup-edit-listed = มี { $host } ในรายการอยู่แล้ว

## Connecting to a machine

setup-connect-title = เชื่อมต่อกับเครื่อง
setup-ssh-going = กำลังเชื่อมต่อผ่าน SSH…
setup-trust = เพิ่งเชื่อมต่อกับเครื่องนี้เป็นครั้งแรก โปรดตรวจสอบฟิงเกอร์พรินต์ ต้องการเชื่อมต่อต่อไปไหม
setup-trust-yes = ใช่
setup-trust-no = ไม่
setup-checking = กำลังตรวจสอบ
setup-print-write = ป้อนฟิงเกอร์พรินต์
setup-print-label = ฟิงเกอร์พรินต์ที่ตรวจดูในเครื่อง
setup-print-match = เทียบแล้วเชื่อมต่อ
setup-print-required = โปรดป้อนฟิงเกอร์พรินต์
setup-print-differs = ฟิงเกอร์พรินต์ไม่ตรงกัน
setup-password = รหัสผ่าน
setup-connect = เชื่อมต่อ
setup-password-required = โปรดป้อนรหัสผ่าน
setup-password-wrong = รหัสผ่านไม่ถูกต้อง โปรดป้อนอีกครั้ง
setup-refused = เชื่อมต่อด้วยคีย์ SSH ไม่ได้ และเครื่องไม่อนุญาตให้ใช้รหัสผ่าน
setup-refused-mac = โปรดลงทะเบียนคีย์สาธารณะของ Mac นี้ในเครื่องนั้น แล้วเชื่อมต่ออีกครั้ง
setup-refused-pc = โปรดลงทะเบียนคีย์สาธารณะของ PC นี้ในเครื่องนั้น แล้วเชื่อมต่ออีกครั้ง

## What is to be installed, before it is

setup-confirm-title = ยืนยันการติดตั้ง
setup-confirm-daemon = เครื่องที่จะติดตั้ง Daemon
setup-confirm-daemon-note = Daemon คือแอปที่ทำงานอยู่ตลอด เพื่อให้ Gasho ควบคุมเอเจนต์ได้
setup-confirm-windows = ติดตั้ง Daemon ในเครื่อง Windows ผ่าน SSH ไม่ได้
setup-relay = เซิร์ฟเวอร์รีเลย์
setup-relay-note = Gasho ต้องมีเซิร์ฟเวอร์รีเลย์ เพื่อเชื่อม Daemon ทั้งหมดเข้าด้วยกัน
setup-relay-windows = ในเครื่อง Windows ต้องติดตั้งเซิร์ฟเวอร์รีเลย์เอง เปิดไฟล์นี้ในเครื่องที่เลือก หากต้องการให้เครื่องอื่นเชื่อมต่อได้ ให้อนุญาตพอร์ต TCP 7742 ในไฟร์วอลล์ Windows ของเครื่องนั้น
setup-relay-windows-off = เซิร์ฟเวอร์รีเลย์ไม่ได้ทำงานใน { $machine } เปิดไฟล์ที่ดาวน์โหลดในเครื่องนั้น แล้วลองอีกครั้ง
setup-relay-best = แนะนำ
setup-relay-find = ค้นหาเครื่อง
setup-relay-none = ไม่พบเครื่อง
setup-install = ติดตั้ง
setup-terminal-run = โปรดรันคำสั่งต่อไปนี้ในเทอร์มินัลของ { $machine }

## The agents, Git and the GitHub CLI

setup-software-title = ติดตั้งซอฟต์แวร์เสริม
setup-software-none = ต้องมีอย่างน้อยหนึ่งอย่างจาก Claude Code, Codex, Antigravity และ Qwen Code
setup-install-all = ติดตั้งในทุกเครื่อง
setup-login = เข้าสู่ระบบ
setup-git-set = ตั้งค่า
setup-choose-machine = เลือกเครื่องสำหรับ { $product }
setup-do-install = ติดตั้งใน { $machine }
setup-do-login = เข้าสู่ระบบใน { $machine }
setup-do-git = ตั้งค่าใน { $machine }
setup-waiting = กำลังรอ
setup-installing = กำลังติดตั้ง
setup-failed = ไม่สำเร็จ
setup-logged-in = เข้าสู่ระบบแล้ว
setup-git-done = ตั้งค่าแล้ว
setup-optional = ไม่บังคับ
setup-left = เหลืออีก { $count } เครื่อง
setup-installing-on = กำลังติดตั้งใน { $machines }
setup-core-installing = กำลังติดตั้งเซิร์ฟเวอร์รีเลย์และ Daemon
setup-not-installed = ติดตั้ง { $product } ใน { $machine } ไม่ได้
setup-relay-unreachable = เชื่อมต่อกับ { $host } ไม่ได้ โปรดตรวจสอบที่อยู่ และดูว่าเซิร์ฟเวอร์รีเลย์ทำงานอยู่หรือไม่
setup-relay-shut-out = เซิร์ฟเวอร์รีเลย์ที่ { $host } ไม่รับการเชื่อมต่อจาก Tailscale โปรดเพิ่ม GASHO_ALLOW_NETS=lan,tailscale ใน ~/.config/gasho/hub.env ของเครื่องนั้น แล้วเริ่ม gasho-hub ใหม่
setup-relay-another = { $server } ไม่ใช่เซิร์ฟเวอร์รีเลย์ที่เลือกไว้ โปรดตรวจสอบที่อยู่
setup-daemon-left = ยกเลิกการลงทะเบียน Daemon ใน { $machine } ไม่ได้ โปรดหยุด Daemon ในเทอร์มินัลของเครื่องนั้น
setup-open = เปิด Gasho
setup-quick-title-mac = Gasho บน Mac นี้
setup-quick-title-pc = Gasho บน PC นี้
setup-quick-installing-mac = กำลังติดตั้งบน Mac นี้
setup-quick-installing-pc = กำลังติดตั้งบน PC นี้
setup-quick-agent = ติดตั้งเอเจนต์
setup-quick-failed = ติดตั้งไม่ได้ { $count } รายการ

## The terms agreed to before a product is installed

setup-terms-title = ติดตั้ง { $product }
setup-terms-note = การติดตั้งถือว่าคุณยอมรับข้อกำหนดต่อไปนี้
setup-terms-on = ติดตั้งใน: { $machines }
setup-terms-use = ข้อกำหนดการใช้งาน
setup-terms-commercial = ข้อกำหนดเชิงพาณิชย์
setup-terms-consumer = ข้อกำหนดสำหรับผู้บริโภค
setup-terms-open = เปิด{ $terms }ของ { $maker }
setup-agree = ยอมรับและติดตั้ง

## Logging in, and Git

setup-login-title = เข้าสู่ระบบ { $product } ใน { $machine }
setup-quick-login = เข้าสู่ระบบ { $product }
setup-login-next = ถัดไปจะเข้าสู่ระบบใน { $machines }
setup-git-title = ตั้งค่า Git
setup-git-note = ชื่อและอีเมลนี้จะถูกบันทึกในคอมมิต
setup-git-on = เครื่อง: { $machines }
setup-git-name = ชื่อ
setup-git-email = อีเมล
setup-git-required = โปรดป้อนชื่อและอีเมล
setup-git-email-invalid = โปรดตรวจสอบรูปแบบของอีเมล

## The server the person has already

setup-hub-title = เชื่อมต่อกับเซิร์ฟเวอร์รีเลย์
setup-hub-address = ที่อยู่ของเซิร์ฟเวอร์รีเลย์
setup-hub-required = โปรดป้อนที่อยู่ของเซิร์ฟเวอร์รีเลย์
setup-hub-invalid = โปรดตรวจสอบรูปแบบของที่อยู่
