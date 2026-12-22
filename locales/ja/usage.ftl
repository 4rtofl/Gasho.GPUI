# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5時間
usage-week = 週
# { $model }: a model's name, such as Fable.
usage-model-week = { $model } 週
usage-limit = 上限
# The length of a limit's window, before the word limit: a window of 5 hours, of 30 days.
usage-span-minutes = { $count }分
usage-span-hours = { $count }時間
usage-span-days = { $count }日

## The limits' names where there is room

usage-five-hour-limit = 5時間の上限
usage-week-limit = 週の上限
usage-week-limit-all = 週の上限（すべてのモデル）
# { $name }: a model, or a group of them.
usage-week-limit-of = 週の上限（{ $name }）
usage-five-hour-limit-of = 5時間の上限（{ $name }）
usage-plan-limit = 使用量の上限
# { $span }: one of usage-week and usage-span-….
usage-span-limit = { $span }の上限

## When a limit starts again

usage-reset-done = リセット済み
usage-reset-at = { $time } にリセット
# { $date } is time-month-day, and { $weekday } one of time-weekdays.
usage-reset-on = { $date }（{ $weekday }）{ $time } にリセット
# In the footer: { $time } is how long until it, such as 2:00.
usage-reset-in = { $time } 後
# In the footer: { $time } is a time (17:00) or a day (11/29).
usage-reset-until = { $time } まで
