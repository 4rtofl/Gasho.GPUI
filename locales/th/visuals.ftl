# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The charts and tables of a reply.

## Lengths of time, as a value of a chart

visuals-seconds = { $seconds } วินาที
visuals-minutes-seconds = { $minutes } นาที { $seconds } วินาที
visuals-minutes = { $minutes } นาที
visuals-hours-minutes = { $hours } ชม. { $minutes } นาที
visuals-hours = { $hours } ชม.

## Around a figure (src/ui/reply_visuals.rs)

visuals-show-table = แสดงตาราง
visuals-hide-table = ซ่อนตาราง
visuals-copy-json = คัดลอก JSON
visuals-json-copied = คัดลอกแล้ว
visuals-source = แหล่งที่มา:{ " " }
visuals-being-made = กำลังเตรียมแผนภูมิ…
visuals-being-made-named = กำลังเตรียมแผนภูมิ… ({ $name })
visuals-not-drawn = วาดแผนภูมิไม่ได้
visuals-not-drawn-named = วาดแผนภูมิไม่ได้ ({ $name })
visuals-more-reasons = อีก { $count } รายการ
visuals-show-block = แสดงบล็อกต้นฉบับ

## What a chart says itself, and the columns of its table (src/ui/reply_visuals/body.rs, src/reply_visual/table.rs)

visuals-no-data = ไม่มีข้อมูล
visuals-too-little-data = ข้อมูลไม่พอ
visuals-total = รวม
visuals-unit = รายการ
visuals-trend = แนวโน้ม
visuals-traffic = ทราฟฟิก
visuals-earnings = รายได้
visuals-last-range = ล่าสุด{ " " }
visuals-share-of-total = { $share } ของทั้งหมด
visuals-point = จุดที่ { $number }
visuals-nth = จุดที่ { $number }
visuals-since-previous-period = เทียบกับช่วงก่อนหน้า
visuals-item = รายการ
visuals-value = ค่า
visuals-previous-value = ค่าก่อนหน้า
visuals-period = ช่วงเวลา
visuals-share = สัดส่วน
visuals-date = วันที่
visuals-interval = ช่วง
visuals-stage = ขั้น
visuals-count = จำนวน
visuals-of-previous-stage = จากขั้นก่อนหน้า
visuals-of-first-stage = จากขั้นแรก
visuals-revenue-source = แหล่งที่มา
visuals-amount = จำนวนเงิน
visuals-since-previous = เทียบช่วงก่อนหน้า
visuals-open = เปิด
visuals-high = สูงสุด
visuals-low = ต่ำสุด
visuals-close = ปิด
visuals-volume = ปริมาณซื้อขาย
visuals-conversion = คอนเวอร์ชันโดยรวม
visuals-biggest-drop = ลดลงมากที่สุด:{ " " }
visuals-to-next-stage = ไปขั้นถัดไป

## A chart of the prices of a stock

visuals-candles-no-price = ไม่มีข้อมูล
visuals-candles-as-of = ณ { $date }
visuals-candles-volume = { " " }· ปริมาณ { $volume }
visuals-candles-waiting = กำลังรอข้อมูล
visuals-candles-no-readout = ไม่มีข้อมูล OHLCV
visuals-candles-loading = กำลังโหลดข้อมูล…
visuals-candles-error = วาดกราฟไม่ได้
visuals-candles-all = ทั้งหมด
visuals-candles-zoom = หมุนล้อเมาส์เพื่อซูม
visuals-candles-pan = ลากเพื่อเลื่อน
visuals-candles-reset = ดับเบิลคลิกเพื่อรีเซ็ต
visuals-candles-reset-zoom = รีเซ็ตการซูม

## Under the table of a chart (src/reply_visual/table.rs)

visuals-table-total = รวม { $total }
visuals-table-range = ตารางแสดงช่วง “{ $range }” (ช่วงอื่น: { $others })
visuals-table-latest = เฉพาะ { $shown } จุดล่าสุด จาก { $count } จุด
visuals-table-range-latest = ตารางแสดงช่วง “{ $range }” (ช่วงอื่น: { $others }) เฉพาะ { $shown } จุดล่าสุด จาก { $count } จุด
visuals-table-days = { $from } – { $to }: รวม { $total } มีความเคลื่อนไหว { $count } วัน (ตารางแสดง { $top } วันที่มากที่สุด)
visuals-table-tab = ตารางแสดง “{ $range }”
visuals-table-earnings = { $period }: รวม { $total }
visuals-table-earnings-previous = { $period }: รวม { $total } (ช่วงก่อนหน้า: { $previous })
visuals-table-bars = ตารางแสดง { $shown } แท่งล่าสุด จาก { $count } แท่ง

## Currencies, before an amount

visuals-yen = ¥
visuals-yuan = CN¥

## A table the agent made (src/ui/reply_visuals/data_table.rs)

visuals-rows-search = ค้นหาแถว…
visuals-rows-count = { $count } แถว
visuals-rows-selected = เลือกไว้ { $count }
visuals-rows-clear-selection = ล้าง
visuals-rows-default-order = เรียง: ลำดับเริ่มต้น
visuals-rows-sort-by = เรียง: { $column }
visuals-rows-no-results = ไม่พบผลลัพธ์
visuals-rows-empty = ยังไม่มีข้อมูล
visuals-rows-no-matches = ไม่มีแถวที่ตรงกับ “{ $query }”
visuals-rows-clear-search = ล้างการค้นหา
visuals-rows-showing = แสดง { $shown } จาก { $total }
visuals-rows-show-more = แสดงอีก { $count }

## What is wrong with a chart (src/reply_visual/check.rs)

visuals-check-text-missing = ต้องมีสตริง
visuals-check-text = ต้องเป็นสตริงที่ไม่ว่าง
visuals-check-number-missing = ต้องมีตัวเลข
visuals-check-number = ต้องเป็นตัวเลข
visuals-check-number-quoted = ตัวเลขนี้เขียนเป็นสตริง ให้ลบเครื่องหมายคำพูดออก
visuals-check-number-from-zero = ต้องเป็นตัวเลขตั้งแต่ 0 ขึ้นไป
visuals-check-amount = ต้องเป็น 0 ขึ้นไป
visuals-check-negative = ใช้ค่าติดลบไม่ได้
visuals-check-text-or-number = ต้องเป็นสตริงหรือตัวเลข
visuals-check-flag = ต้องเป็น true หรือ false
visuals-check-list-missing = ต้องมีอาร์เรย์
visuals-check-list = ต้องเป็นอาร์เรย์
visuals-check-list-short = ต้องมีอย่างน้อย { $count } รายการ
visuals-check-numbers = ต้องเป็นอาร์เรย์ของตัวเลข
visuals-check-texts = ต้องเป็นอาร์เรย์ของสตริง
visuals-check-object = ต้องเป็นออบเจ็กต์
visuals-check-shape = ต้องเขียนในรูปแบบ { $shape }
visuals-check-one-of = ต้องเป็นค่าใดค่าหนึ่งต่อไปนี้: { $values }
visuals-check-unit = ต้องเป็นสตริงที่ยาวไม่เกิน 8 อักขระ
visuals-check-currency = ต้องเป็นรหัส ISO 4217 สามตัวอักษร เช่น JPY หรือ USD
visuals-check-currency-unused = ไม่ได้ใช้สกุลเงิน เพราะ style ไม่ใช่ currency
visuals-check-digits = ต้องเป็นจำนวนเต็ม 0–6
visuals-check-sorted = เรียงตามวันที่แล้ว
visuals-check-same-date = มีวันที่ซ้ำกัน { $count } รายการ จึงเก็บรายการหลังไว้
visuals-check-trend-short = ไม่วาดเส้นเล็ก เพราะมีตัวเลขไม่ถึง { $count } ค่า
visuals-check-trend-labels = ต้องมีจำนวนรายการเท่ากับ trend
visuals-check-trend-missing = ต้องมีอาร์เรย์ของตัวเลขสำหรับแนวโน้ม
visuals-check-bad-metric = “{ $name }” ดูเหมือนตัวชี้วัดที่ยิ่งเพิ่มยิ่งแย่ ถ้าใช่ ให้ตั้ง "goodWhen": "down"
visuals-check-bad-amount = “{ $name }” ดูเหมือนปริมาณที่ยิ่งเพิ่มยิ่งแย่ ถ้าใช่ ให้ตั้ง "goodWhen": "down"
visuals-check-bad-money = “{ $name }” ดูเหมือนจำนวนเงินที่ยิ่งเพิ่มยิ่งแย่ ถ้าใช่ ให้ตั้ง "goodWhen": "down"
visuals-check-too-many = มีได้ไม่เกิน 8 รายการ เพื่อไม่ให้ใช้สีซ้ำ ให้รวมรายการเล็กๆ เป็น “อื่นๆ”
visuals-check-many-stats = มี { $count } รายการ ถ้ามีตั้งแต่ 5 รายการขึ้นไป ตารางจะอ่านง่ายกว่า
visuals-check-many-series = ถ้ามีมากกว่า 5 ชุดข้อมูล จะแยกด้วยสีได้ยาก
visuals-check-many-channels = ถ้ามีมากกว่า 5 แหล่งที่มา จะแยกด้วยสีได้ยาก
visuals-check-many-bars = มี { $count } รายการ ถ้ามีมากกว่า 24 รายการ ป้ายชื่อใต้แผนภูมิบางส่วนจะไม่แสดง
visuals-check-many-slices = มี { $count } รายการ ถ้ามีตั้งแต่ 6 รายการขึ้นไป จะแยกจากมุมได้ยาก ใช้ bar-chart ดีกว่า
visuals-check-many-ranges = ถ้ามีตั้งแต่ 5 ช่วงขึ้นไป ปุ่มจะไม่พอดีกับหน้าจอแคบ
visuals-check-many-points = มี { $count } จุด มีได้ไม่เกิน { $most } จุด
visuals-check-key-twice = ใช้ key “{ $key }” ซ้ำกัน
visuals-check-no-value = วาดเป็น 0 เพราะไม่มีค่า
visuals-check-no-series = key นี้ไม่มีใน series จึงไม่วาด
visuals-check-negative-bars = มีค่าติดลบ { $count } ค่า แผนภูมิแท่งจะวาดเป็น 0 ให้แสดงการเพิ่มลด ด้วยข้อความหรือตาราง
visuals-check-negative-as-zero = ค่าติดลบจะวาดเป็น 0
visuals-check-one-slice = มีเพียง 1 รายการ ถ้าจะแสดงสัดส่วน ให้เพิ่มส่วนที่เหลือเป็นรายการด้วย
visuals-check-total-zero = วาดไม่ได้ เพราะผลรวมเป็น 0
visuals-check-more-than-before = มากกว่าขั้นก่อนหน้า ({ $stage }) สัดส่วนที่หายไปจึงติดลบ ถ้าไม่ได้ลดลงทุกขั้น ใช้ bar-chart ดีกว่า
visuals-check-ranges = ต้องเขียนในรูปแบบ { "{" } "<ช่วง>": [{ "{" } "date", "value" { "}" }] { "}" }
visuals-check-no-range = ไม่มี “{ $range }” ใน ranges จึงแสดงช่วงแรก
visuals-check-point = ต้องเขียนในรูปแบบ { "{" } "label", "values": { "{" } "<id>": ตัวเลข { "}" } { "}" }
visuals-check-heatmap-unit = ทูลทิปจะอ่านง่ายขึ้น ถ้าเขียนใน unit ว่ากำลังนับอะไร เช่น “คอมมิต” หรือ “เซสชัน”
visuals-check-heatmap-long = วาดเฉพาะ 53 สัปดาห์ล่าสุด
visuals-check-heatmap-short = ถ้าสั้นกว่า 2 สัปดาห์ จะไม่เห็นรูปแบบ ใช้ bar-chart ดีกว่า
visuals-check-candle = ราคาสูงสุดต่ำกว่าราคาเปิดหรือปิด หรือราคาต่ำสุดสูงกว่าราคาเปิดหรือปิด
visuals-check-more-candles = มีอีก { $count } แท่งที่ราคาไม่สอดคล้องกัน
visuals-check-many-columns = มีได้ไม่เกิน { $count } คอลัมน์
visuals-check-many-rows = มีได้ไม่เกิน { $count } แถว
visuals-check-many-cells = มี { $count } เซลล์ มีได้ไม่เกิน { $most } เซลล์
visuals-check-format-unused = ไม่ได้ใช้ format เพราะไม่ใช่คอลัมน์ number หรือ sparkline
visuals-check-good-when-unused = ไม่ได้ใช้ goodWhen เพราะไม่ใช่คอลัมน์ delta
visuals-check-no-column = key นี้ไม่มีใน columns จึงไม่แสดง
visuals-check-no-sort-column = ไม่มี “{ $key }” ใน columns จึงไม่เรียงแถว
visuals-check-sort-sparkline = เรียงตามคอลัมน์ sparkline ไม่ได้
visuals-check-json-too-large = JSON ใหญ่กว่า { $size } KB ให้ลดจำนวนจุด หรือรวมจุดเข้าด้วยกัน
visuals-check-json = อ่านเป็น JSON ไม่ได้: { $error }
visuals-check-json-trailing-comma = อ่านเป็น JSON ไม่ได้ ให้ลบ “,” หลังรายการสุดท้าย
visuals-check-json-comment = อ่านเป็น JSON ไม่ได้ ใส่คอมเมนต์ใน JSON ไม่ได้
visuals-check-json-object = ต้องเป็นออบเจ็กต์ JSON ({ "{" } … { "}" })
visuals-check-no-component = ต้องมีชื่อคอมโพเนนต์ ({ $names })
visuals-check-unknown-component = ไม่มีคอมโพเนนต์ชื่อ “{ $component }” ({ $names })
visuals-check-live-line-chart = { $component }: ใช้ในคำตอบไม่ได้ เพราะต้องมีแหล่งข้อมูลที่ส่งค่ามาตลอด (จะออกแบบแยกในระยะที่ 3) ถ้าเป็นข้อมูลที่ผ่านมา ให้ใช้ interactive-area-chart
visuals-check-pull-to-refresh = { $component }: ใช้สำหรับดึงลงเพื่อรีเฟรช ไม่ใช่สำหรับแสดงข้อมูล
visuals-check-version = เวอร์ชันของรูปแบบคือ 1
visuals-check-title = ถ้าใส่ title จะรู้ว่าแผนภูมิแสดงอะไร โดยไม่ต้องอ่านข้อความ
visuals-check-source = ถ้าใส่ที่มาของตัวเลข (source) ผู้อ่านจะตรวจสอบได้
visuals-check-key-unused = คอมโพเนนต์นี้ไม่ใช้รายการนี้ จึงข้ามไป
