# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## 表示

settings-display = 表示
# Under 「表示」 in the list of the settings.
settings-display-value = 会話の文字 { $size }px
# What 「設定を探す」 finds 「表示」 by, never shown.
settings-display-words = 会話の文字の大きさ 見本 標準に戻す

settings-text-size = 会話の文字の大きさ
# In the bubble of the 「i」 beside the title, as the other cards' descriptions are; last, where the setting is kept.
settings-text-size-description = セッション画面の会話の文字です。入力欄の文字は変わりません。この端末だけの設定です。
# Right after the size, such as 14px.
settings-text-size-standard = （標準）
settings-text-size-reset = 標準に戻す
settings-text-size-smaller = 小さくする
settings-text-size-larger = 大きくする
settings-text-size-sample = 見本
settings-text-size-not-saved = 文字の大きさを保存できませんでした。{ $error }

# The conversation shown as the sample, in Markdown: what a person asks an agent, and its answer.
settings-sample-request = ログインのボタンが押せないことがある。原因を調べて直して
settings-sample-cause = 原因は、ボタンを押せなくする条件でした。メールアドレスの前後に**空白**が入っていると、形式が正しくないと判定されていました。
settings-sample-trimmed = 前後の空白を除いてから判定するように直しました
settings-sample-tested = `LoginForm` のテストを1件足しました

## Errors

settings-file-missing = 設定ファイルが見つかりません。
