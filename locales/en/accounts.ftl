# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Accounts
# Under the title, on the accounts' screen.
accounts-note = The accounts on each working server: Claude Code, Codex, Antigravity, and API connections.
accounts-note-two-agents = The Claude Code and Codex accounts on each working server.
accounts-no-machines = No working servers yet.
accounts-awaiting-machines = Waiting for the list of working servers…
accounts-no-agents = Couldn’t find Claude Code or Codex.
accounts-agents-untold = This gasho-daemon doesn’t report the state of its agents.
accounts-daemon-too-old = This gasho-daemon doesn’t support logging in or switching accounts on this screen. Update it to use them.
# Over the command that logs in.
accounts-log-in-by-command = To log in, run this command on the working server.
accounts-none = No accounts.
# { "+" } is the button by the working server's name.
accounts-none-add = No accounts. Add one with +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API connection
accounts-how-claude = Log in with a browser, then paste a code
accounts-how-codex = Enter a device code in a browser
accounts-how-antigravity = Log in with Google, then paste a code
accounts-how-api = Register a URL, model, and API key

## An account

# What an account is called that has no address to call it by; it may be in a sentence.
accounts-home = Existing login on this machine
accounts-no-address = Account with an unknown address
accounts-this-one = this account
accounts-state-ready = Ready to use
accounts-state-logged-out = Not logged in
accounts-state-unchecked = Couldn’t check its state
accounts-state-unknown = State unknown
accounts-no-limits = Not a Claude.ai plan, so it has no usage limits
accounts-reading-usage = Loading usage…

## The buttons of the list

accounts-add = Add account
accounts-log-in = Log in
accounts-log-out = Log out
accounts-make-default = Make default

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] { $count } Codex turn is running now. Switching restarts Codex, which stops that turn. Switch anyway?
   *[other] { $count } Codex turns are running now. Switching restarts Codex, which stops those turns. Switch anyway?
}
accounts-ask-log-out = Log out of { $name }?
accounts-ask-log-out-default = Log out of { $name }? It’s the default account, so the default goes back to the existing login on this machine.
# { $provider }: the kind, such as Claude Code.
accounts-ask-log-out-of = Log out of { $name } ({ $provider })?
# Over the list of the sessions.
accounts-ask-log-out-in-use = The sessions below are using { $name }. If you log out, they can’t go on with this account. Log out anyway?
accounts-ask-remove-api = Remove the API connection “{ $name }”? Its key is deleted from this machine too.
# Over the list of the sessions.
accounts-ask-remove-api-in-use = The sessions below are using the API connection “{ $name }”. If you remove it, they can’t go on with it. Remove it anyway?
accounts-switch-now = Stop and switch
accounts-log-out-now = Log out
accounts-remove-now = Remove

## What was done, under the accounts

accounts-logged-in = Logged in.
accounts-logged-out = Logged out of { $name }.
accounts-removed = Removed { $name }.
accounts-added = Added { $name }.
accounts-cvp-on = Turned on CVP for { $name }. This account’s Opus, Sonnet, and Mythos sessions show “CVP” by the model name.
accounts-cvp-off = Turned off CVP for { $name }.
accounts-switched = Switched to { $name }. New sessions will use it.
# { $count }: how many of Codex's turns stopped.
accounts-switched-stopped = { $count ->
    [one] Switched to { $name }. { $count } Codex turn was stopped.
   *[other] Switched to { $name }. { $count } Codex turns were stopped.
}
# { $provider }: the kind it is now the default of, such as Codex.
accounts-default-set = { $name } is now the default for { $provider }. New sessions will use it.
accounts-default-set-stopped = { $count ->
    [one] { $name } is now the default for { $provider }. { $count } Codex turn was stopped.
   *[other] { $name } is now the default for { $provider }. { $count } Codex turns were stopped.
}
accounts-failed = That didn’t work.

## A login under way

accounts-open-login-page = Open login page
accounts-copy-url = Copy URL
accounts-login-page = 1. Open the login page and log in.
accounts-login-enter-code = 2. Enter this code on the page.
accounts-login-paste-code = 2. Paste the code the page shows after you log in.
# In the empty field.
accounts-code = Code
accounts-send-code = Send
accounts-login-waiting = Waiting for the login to finish…
accounts-cancel-login = Cancel

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

# { $provider }: Claude Code, Codex or Antigravity.
accounts-add-title = Add an account for { $provider }
accounts-add-api-title = Register an API connection
# { $machine }: the working server's name.
accounts-add-saved-on = It will be saved on { $machine }
# { $detail }: the kind and the plan or the model, such as Claude Code · Max.
accounts-add-done = Added { $detail }
accounts-step-page = Open the login page and log in
accounts-step-google = Log in with your Google account
accounts-step-enter-code = Enter this code on the page
accounts-step-paste-code = Paste the code the page shows after you log in
accounts-step-paste-code-google = Paste the authorization code the page shows
accounts-step-wait = Wait for the login to finish
accounts-login-starting = Starting the login…
accounts-login-again = Start again
accounts-login-not-started = Couldn’t start the login.
accounts-code-refused = The code didn’t work.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = The URL of an Anthropic-compatible API
accounts-api-model = Model name
accounts-api-context = Context (optional)
accounts-api-key = API key
accounts-api-key-note = Saved only on this working server. The Gasho server doesn’t keep it.
accounts-api-key-show = Show key
accounts-api-key-hide = Hide key
accounts-api-name-wrong = The name must be 1–{ $max } characters, with no control characters.
accounts-api-model-wrong = The model name must be 1–{ $max } characters, with no control characters.
accounts-api-context-wrong = The context must be 1–{ $max } tokens.
accounts-api-key-wrong = The API key must be one line of 1–{ $max } bytes, with no spaces or control characters.
accounts-api-url-wrong = The URL isn’t valid.
accounts-api-url-scheme = The URL must start with https:// or http://.
accounts-api-url-login = The URL can’t contain a user name or password.
accounts-api-url-far = An http URL works only for this machine, a private address, or a Tailscale address. Use https for anything else.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Switch account
accounts-switch-about = Pauses this session and resumes the same conversation with the account you pick. The prompt cache is lost, so the next reply takes longer and uses more of your limit.
accounts-switch-about-paused = This session is paused. When it next resumes, it will use the account you pick.
accounts-switch-current = Current account: { $name }
accounts-switch-run = Switch
accounts-switch-running = Switching…
accounts-switch-failed = Couldn’t switch accounts.
# Why the session cannot be switched, in the words gasho-daemon refuses with.
accounts-switch-not-claude = Only Claude Code sessions can switch accounts.
accounts-switch-api-stays = A conversation on an API connection can’t switch to another account (so that its contents aren’t sent to a different service).
accounts-switch-in-turn = You can’t switch accounts during a turn. Switch once the session is ready for input.
accounts-switch-input-waits = A prompt is waiting its turn to be sent. Switch once it’s sent and the session is ready for input.
accounts-switch-background = Background work is running. Switch once it finishes or you stop it.
accounts-switch-no-target = There’s no account to switch to. Log in on the Accounts screen.
