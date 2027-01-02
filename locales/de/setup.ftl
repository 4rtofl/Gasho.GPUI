# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = Loslegen
setup-method = Art der Einrichtung
setup-method-note = Die Servereinrichtung kann jederzeit gestartet werden.
setup-quick = Schnelleinrichtung
setup-quick-note-mac = Richtet Gasho auf diesem Mac ein.
setup-quick-note-pc = Richtet Gasho auf diesem PC ein.
setup-servers = Servereinrichtung
setup-servers-note = Stellt eine SSH-Verbindung zu Ihren Servern her und richtet Gasho dort ein.
setup-have-server = Gasho-Server schon vorhanden?
setup-daemon-stopped = Daemon läuft nicht
setup-daemon-not-ready = Daemon konnte nicht vorbereitet werden.
setup-back = Zurück zur Einrichtung

## The machines

setup-step-machines = Rechner
setup-step-software = Weitere Software
setup-machines-title = Rechner für Ihre Agenten
setup-machines-note = Fügen Sie per SSH die Rechner hinzu, auf denen Ihre Agenten arbeiten sollen.
setup-machines-none = Keine Rechner gefunden, mit denen Sie schon verbunden waren.
setup-machine-add = Rechner hinzufügen
setup-os-unknown = Unbekanntes OS
setup-connecting = Wird verbunden
setup-ssh-unreachable = Keine Verbindung zu { $host } möglich. Bitte die Adresse prüfen und ob dort ein SSH-Server läuft.
setup-next = Weiter

## Adding a machine

setup-add-title = Rechner hinzufügen
setup-add-name = Anzeigename
setup-add-host = Hostname
setup-add-more = Erweiterte Einstellungen
setup-add-port = Port (optional)
setup-add = Hinzufügen
setup-add-required = Bitte Anzeigenamen und Hostnamen eingeben.
setup-port-invalid = Bitte eine Portnummer von 1 bis 65535 eingeben.
setup-add-already = { $host } wurde bereits hinzugefügt.

## Editing how a machine is connected to

setup-edit = Verbindung bearbeiten
setup-edit-user = Benutzername
setup-edit-address = Adresse des Rechners
setup-edit-port = Port
setup-edit-rejoins = Nach dem Speichern wird die Verbindung mit den neuen Angaben neu hergestellt.
setup-edit-required = Bitte den Benutzernamen und die Adresse des Rechners eingeben.
setup-edit-listed = { $host } ist bereits in der Liste.

## Connecting to a machine

setup-connect-title = Mit dem Rechner verbinden
setup-ssh-going = SSH-Verbindung wird hergestellt …
setup-trust = Dies ist die erste Verbindung zu diesem Rechner. Bitte den Fingerabdruck prüfen. Verbindung fortsetzen?
setup-trust-yes = Ja
setup-trust-no = Nein
setup-checking = Wird geprüft
setup-print-write = Fingerabdruck eingeben
setup-print-label = Auf dem Rechner ermittelter Fingerabdruck
setup-print-match = Vergleichen und verbinden
setup-print-required = Bitte den Fingerabdruck eingeben.
setup-print-differs = Die Fingerabdrücke stimmen nicht überein.
setup-password = Passwort
setup-connect = Verbinden
setup-password-required = Bitte das Passwort eingeben.
setup-password-wrong = Das Passwort ist falsch. Bitte erneut eingeben.
setup-refused = Die Verbindung mit einem SSH-Schlüssel ist fehlgeschlagen, und die Anmeldung mit Passwort ist nicht erlaubt.
setup-refused-mac = Registrieren Sie den öffentlichen Schlüssel dieses Macs auf dem Rechner und stellen Sie die Verbindung dann erneut her.
setup-refused-pc = Registrieren Sie den öffentlichen Schlüssel dieses PCs auf dem Rechner und stellen Sie die Verbindung dann erneut her.

## What is to be installed, before it is

setup-confirm-title = Installation bestätigen
setup-confirm-daemon = Rechner, auf denen Daemon installiert wird
setup-confirm-daemon-note = Daemon ist eine dauerhaft laufende App, über die Gasho die Agenten steuert.
setup-confirm-windows = Auf Windows-Rechnern kann Daemon nicht über SSH installiert werden.
setup-relay = Relay-Server
setup-relay-note = Gasho braucht einen Relay-Server, der alle Daemons zusammenführt.
setup-relay-windows = Auf einem Windows-Rechner installieren Sie den Relay-Server selbst. Öffnen Sie diese Datei auf dem gewählten Rechner. Damit sich andere Rechner verbinden können, geben Sie dort in der Windows-Firewall den TCP-Port 7742 frei.
setup-relay-windows-off = Auf { $machine } läuft der Relay-Server nicht. Öffnen Sie dort die heruntergeladene Datei und versuchen Sie es erneut.
setup-relay-best = Empfohlen
setup-relay-find = Rechner suchen
setup-relay-none = Keine Rechner gefunden.
setup-install = Installieren
setup-terminal-run = Bitte diesen Befehl in einem Terminal auf { $machine } ausführen.

## The agents, Git and the GitHub CLI

setup-software-title = Weitere Software installieren
setup-software-none = Mindestens eines davon ist erforderlich: Claude Code, Codex, Antigravity oder Qwen Code.
setup-install-all = Auf allen installieren
setup-login = Anmelden
setup-git-set = Einrichten
setup-choose-machine = Rechner für { $product } wählen
setup-do-install = Auf { $machine } installieren
setup-do-login = Auf { $machine } anmelden
setup-do-git = Auf { $machine } einrichten
setup-waiting = Wartet
setup-installing = Wird installiert
setup-failed = Fehlgeschlagen
setup-logged-in = Angemeldet
setup-git-done = Eingerichtet
setup-optional = Optional
setup-left = Noch { $count } Rechner
setup-installing-on = Wird auf { $machines } installiert
setup-core-installing = Relay-Server und Daemon werden installiert
setup-not-installed = Installation auf { $machine } fehlgeschlagen: { $product }
setup-relay-unreachable = Keine Verbindung zu { $host } möglich. Bitte die Adresse prüfen und ob der Relay-Server läuft.
setup-relay-shut-out = Der Relay-Server auf { $host } nimmt keine Verbindungen über Tailscale an. Bitte auf diesem Rechner GASHO_ALLOW_NETS=lan,tailscale in ~/.config/gasho/hub.env eintragen und gasho-hub neu starten.
setup-relay-another = { $server } ist nicht der gewählte Relay-Server. Bitte die Adresse prüfen.
setup-daemon-left = Die Registrierung von Daemon auf { $machine } konnte nicht aufgehoben werden. Bitte Daemon dort in einem Terminal stoppen.
setup-open = Gasho öffnen
setup-quick-title-mac = Gasho auf diesem Mac
setup-quick-title-pc = Gasho auf diesem PC
setup-quick-installing-mac = Wird auf diesem Mac installiert
setup-quick-installing-pc = Wird auf diesem PC installiert
setup-quick-agent = Agent installieren
setup-quick-failed = { $count ->
    [one] { $count } Programm konnte nicht installiert werden
   *[other] { $count } Programme konnten nicht installiert werden
}

## The terms agreed to before a product is installed

setup-terms-title = { $product } installieren
setup-terms-note = Mit der Installation stimmen Sie diesen Bedingungen zu.
setup-terms-on = Installation auf: { $machines }
setup-terms-use = Nutzungsbedingungen
setup-terms-commercial = Kommerzielle Nutzungsbedingungen
setup-terms-consumer = Nutzungsbedingungen für Verbraucher
setup-terms-open = { $terms } öffnen ({ $maker })
setup-agree = Zustimmen und installieren

## Logging in, and Git

setup-login-title = Auf { $machine } bei { $product } anmelden
setup-quick-login = Bei { $product } anmelden
setup-login-next = Danach folgt die Anmeldung auf { $machines }.
setup-git-title = Git einrichten
setup-git-note = Dieser Name und diese E-Mail-Adresse werden in Ihren Commits gespeichert.
setup-git-on = Rechner: { $machines }
setup-git-name = Name
setup-git-email = E-Mail-Adresse
setup-git-required = Bitte einen Namen und eine E-Mail-Adresse eingeben.
setup-git-email-invalid = Bitte das Format der E-Mail-Adresse prüfen.

## The server the person has already

setup-hub-title = Mit einem Relay-Server verbinden
setup-hub-address = Adresse des Relay-Servers
setup-hub-required = Bitte die Adresse des Relay-Servers eingeben.
setup-hub-invalid = Bitte das Format der Adresse prüfen.
