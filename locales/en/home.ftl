# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The numbers at the top

home-busy = Working
home-waiting = Waiting for you
home-idle = Idle
home-sent = Prompts sent
home-tokens = Tokens

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Sent { $count } file
   *[other] Sent { $count } files
}
home-did-send-prompt = Sent a prompt
# { $did }: one of the texts below. { $what }: what it was done to, such as a command.
home-did-what = { $did }: { $what }
home-did-allow = Allowed
home-did-allow-always = Always allowed
home-did-deny = Denied
home-did-answer = Answered a question
home-did-approve = Approved the plan
home-did-revise = Asked for changes to the plan
home-did-answer-permission = Answered a permission request
home-did-stop-at-question = Stopped without answering the question
home-did-stop-at-plan = Stopped without approving the plan
