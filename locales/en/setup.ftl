# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = Get started
setup-method = How to set up
setup-method-note = You can run the server setup at any time.
# The quick setup: Gasho on the computer the app runs on, with no server. What it does, on a Mac and elsewhere.
setup-quick = Quick setup
setup-quick-note-mac = Sets up Gasho on this Mac.
setup-quick-note-pc = Sets up Gasho on this PC.
setup-servers = Server setup
setup-servers-note = Connects to your servers over SSH and sets up Gasho on them.
setup-have-server = Already have a Gasho server?
# The app was used with the gasho-daemon of this computer, which does not run. A button under it starts it again.
setup-daemon-stopped = Daemon isn’t running
setup-daemon-not-ready = Couldn’t get Daemon ready.
# A link from the screen to register at, back to the setup.
setup-back = Back to setup

## The machines

# The two steps, at the top of the pages.
setup-step-machines = Machines
setup-step-software = Other software
setup-machines-title = Machines to run agents on
setup-machines-note = Add the machines your agents will work on, over SSH.
setup-machines-none = No machines you have connected to were found.
setup-machine-add = Add a machine
setup-os-unknown = Unknown OS
# While a machine or a server is being connected to.
setup-connecting = Connecting
setup-ssh-unreachable = Can’t connect to { $host }. Check the address and that an SSH server is running there.
setup-next = Next

## Adding a machine

setup-add-title = Add a machine
setup-add-name = Display name
setup-add-host = Host name
setup-add-more = Advanced settings
setup-add-port = Port (optional)
setup-add = Add
setup-add-required = Enter a display name and a host name.
setup-port-invalid = Enter a port number from 1 to 65535.
setup-add-already = { $host } has already been added.

## Editing how a machine is connected to

setup-edit = Edit connection
setup-edit-user = User name
setup-edit-address = Machine address
setup-edit-port = Port
setup-edit-rejoins = Saving connects again with the new details.
setup-edit-required = Enter a user name and the machine’s address.
setup-edit-listed = { $host } is already in the list.

## Connecting to a machine

setup-connect-title = Connect to the machine
setup-ssh-going = Connecting over SSH…
setup-trust = You haven’t connected to this machine before. Check its fingerprint. Continue connecting?
setup-trust-yes = Yes
setup-trust-no = No
setup-checking = Checking
setup-print-write = Enter the fingerprint
setup-print-label = Fingerprint you found on the machine
# The button that compares the fingerprint written with the machine's, and connects where they are the same.
setup-print-match = Compare and connect
setup-print-required = Enter the fingerprint.
setup-print-differs = The fingerprints don’t match.
setup-password = Password
# The button that connects with the password.
setup-connect = Connect
setup-password-required = Enter the password.
setup-password-wrong = The password is wrong. Enter it again.
setup-refused = Couldn’t connect with an SSH key, and the machine doesn’t allow passwords.
# On macOS, and elsewhere.
setup-refused-mac = Register this Mac’s public key on the machine, then connect again.
setup-refused-pc = Register this PC’s public key on the machine, then connect again.

## What is to be installed, before it is

setup-confirm-title = Confirm installation
setup-confirm-daemon = Machines to install Daemon on
setup-confirm-daemon-note = Daemon is an app that keeps running so that Gasho can control agents.
setup-confirm-windows = Daemon can’t be installed on Windows machines over SSH.
# The machine gasho-hub runs on, which every Daemon connects to.
setup-relay = Relay server
setup-relay-note = Gasho needs a relay server that brings the Daemons together.
# Under the machine picked for the relay server, where it is on Windows. A link to the file follows.
setup-relay-windows = On a Windows machine, you install the relay server yourself. Open this file on the machine you chose. For other machines to connect, allow TCP port 7742 in Windows Firewall there.
# The installation stopped, as nothing answers on the Windows machine picked for the relay server.
setup-relay-windows-off = The relay server isn’t running on { $machine }. Open the file you downloaded on that machine, then try again.
# Beside the machine best for it.
setup-relay-best = Recommended
setup-relay-find = Search machines
setup-relay-none = No machines found.
setup-install = Install
# Over a command, such as “qwen”.
setup-terminal-run = Run this command in a terminal on { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Install other software
setup-software-none = You need at least one of Claude Code, Codex, Antigravity and Qwen Code.
setup-install-all = Install on all
setup-login = Log in
# The button that gives Git the person's name and email address.
setup-git-set = Set up
# The button beside it that lists the machines, said as its tooltip.
setup-choose-machine = Choose a machine for { $product }
# The rows of that list.
setup-do-install = Install on { $machine }
setup-do-login = Log in on { $machine }
setup-do-git = Set up on { $machine }
setup-waiting = Waiting
setup-installing = Installing
setup-failed = Failed
setup-logged-in = Logged in
setup-git-done = Set up
setup-optional = Optional
# The machines a product is not on yet, under the button that installs it.
setup-left = { $count ->
    [one] { $count } machine left
   *[other] { $count } machines left
}
setup-installing-on = Installing on { $machines }
setup-core-installing = Installing the relay server and Daemon
# What was not: “Relay server”, "Daemon", or a product.
setup-not-installed = Couldn’t install on { $machine }: { $product }
setup-relay-unreachable = Can’t connect to { $host }. Check the address and that the relay server is running.
# What the relay server was set to before the setup lets nothing in from Tailscale, and is left as it is.
setup-relay-shut-out = The relay server at { $host } doesn’t accept connections from Tailscale. Add GASHO_ALLOW_NETS=lan,tailscale to ~/.config/gasho/hub.env on that machine, then restart gasho-hub.
# Another server answers at the address of the relay server: what was registered there was taken back.
setup-relay-another = { $server } isn’t the relay server you chose. Check the address.
# Under the one before, where it was not.
setup-daemon-left = Couldn’t unregister Daemon on { $machine }. Stop Daemon in a terminal there.
setup-open = Open Gasho
# The heading of its page, once there is an agent, and while something is installed there.
setup-quick-title-mac = Gasho on this Mac
setup-quick-title-pc = Gasho on this PC
setup-quick-installing-mac = Installing on this Mac…
setup-quick-installing-pc = Installing on this PC…
# The heading before there is an agent.
setup-quick-agent = Install an agent
# { $count }: how many of the agents, Git and the GitHub CLI.
setup-quick-failed = { $count ->
    [one] Couldn’t install { $count } item
   *[other] Couldn’t install { $count } items
}

## The terms agreed to before a product is installed

setup-terms-title = Install { $product }
setup-terms-note = Installing it means you agree to these terms.
setup-terms-on = Install on: { $machines }
setup-terms-use = Terms of use
setup-terms-commercial = Commercial terms
setup-terms-consumer = Consumer terms
# The tooltip of a link to the terms of a company.
setup-terms-open = Open { $terms } ({ $maker })
setup-agree = Agree and install

## Logging in, and Git

setup-login-title = Log in to { $product } on { $machine }
setup-quick-login = Log in to { $product }
setup-login-next = Next, you will log in on { $machines }.
setup-git-title = Set up Git
setup-git-note = This name and email address are recorded in your commits.
setup-git-on = Machines: { $machines }
# The name of the person, as Git writes it in their commits.
setup-git-name = Name
setup-git-email = Email address
setup-git-required = Enter a name and an email address.
setup-git-email-invalid = Check the format of the email address.

## The server the person has already

setup-hub-title = Connect to a relay server
setup-hub-address = Relay server address
setup-hub-required = Enter the relay server’s address.
setup-hub-invalid = Check the format of the address.
