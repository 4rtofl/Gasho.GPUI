# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Konten
accounts-note = Die Konten auf jedem Arbeitsserver: Claude Code, Codex, Antigravity und API-Verbindungen.
accounts-note-two-agents = Die Konten für Claude Code und Codex auf jedem Arbeitsserver.
accounts-no-machines = Noch keine Arbeitsserver.
accounts-awaiting-machines = Warten auf die Liste der Arbeitsserver …
accounts-no-agents = Weder Claude Code noch Codex wurde gefunden.
accounts-agents-untold = Dieser gasho-daemon meldet den Status seiner Agenten nicht.
accounts-daemon-too-old = Dieser gasho-daemon unterstützt das Anmelden und Wechseln von Konten auf dieser Seite nicht. Nach einem Update ist beides möglich.
accounts-log-in-by-command = Zum Anmelden bitte diesen Befehl auf dem Arbeitsserver ausführen.
accounts-none = Keine Konten.
accounts-none-add = Keine Konten. Mit + eines hinzufügen.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = API-Verbindung
accounts-how-claude = Im Browser anmelden und einen Code einfügen
accounts-how-codex = Einen Gerätecode im Browser eingeben
accounts-how-antigravity = Mit Google anmelden und einen Code einfügen
accounts-how-api = URL, Modell und API-Schlüssel registrieren

## An account

accounts-home = Anmeldung auf diesem Rechner
accounts-no-address = Konto mit unbekannter Adresse
accounts-this-one = dieses Konto
accounts-state-ready = Einsatzbereit
accounts-state-logged-out = Nicht angemeldet
accounts-state-unchecked = Status konnte nicht geprüft werden
accounts-state-unknown = Status unbekannt
accounts-no-limits = Kein Claude.ai-Abo, daher keine Nutzungslimits
accounts-reading-usage = Nutzung wird geladen …

## The buttons of the list

accounts-add = Konto hinzufügen
accounts-log-in = Anmelden
accounts-log-out = Abmelden
accounts-make-default = Als Standard

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] Derzeit läuft { $count } Codex-Runde. Beim Wechsel wird Codex neu gestartet und diese Runde gestoppt. Trotzdem wechseln?
   *[other] Derzeit laufen { $count } Codex-Runden. Beim Wechsel wird Codex neu gestartet und diese Runden werden gestoppt. Trotzdem wechseln?
}
accounts-ask-log-out = { $name } abmelden?
accounts-ask-log-out-default = { $name } abmelden? Es ist das Standardkonto. Standard ist danach wieder die vorhandene Anmeldung auf diesem Rechner.
accounts-ask-log-out-of = { $name } ({ $provider }) abmelden?
accounts-ask-log-out-in-use = Die folgenden Sitzungen verwenden { $name }. Nach dem Abmelden können sie mit diesem Konto nicht mehr fortgesetzt werden. Trotzdem abmelden?
accounts-ask-remove-api = API-Verbindung „{ $name }“ entfernen? Auch ihr Schlüssel wird auf diesem Rechner gelöscht.
accounts-ask-remove-api-in-use = Die folgenden Sitzungen verwenden die API-Verbindung „{ $name }“. Nach dem Entfernen können sie damit nicht mehr fortgesetzt werden. Trotzdem entfernen?
accounts-switch-now = Stoppen und wechseln
accounts-log-out-now = Abmelden
accounts-remove-now = Entfernen

## What was done, under the accounts

accounts-logged-in = Angemeldet.
accounts-logged-out = Abgemeldet: { $name }.
accounts-removed = Entfernt: { $name }.
accounts-added = Hinzugefügt: { $name }.
accounts-cvp-on = CVP aktiviert für { $name }. In Sitzungen dieses Kontos mit Opus, Sonnet und Mythos steht „CVP“ neben dem Modellnamen.
accounts-cvp-off = CVP deaktiviert für { $name }.
accounts-switched = Jetzt aktiv: { $name }. Neue Sitzungen verwenden dieses Konto.
accounts-switched-stopped = { $count ->
    [one] Jetzt aktiv: { $name }. { $count } Codex-Runde wurde gestoppt.
   *[other] Jetzt aktiv: { $name }. { $count } Codex-Runden wurden gestoppt.
}
accounts-default-set = Neuer Standard für { $provider }: { $name }. Neue Sitzungen verwenden dieses Konto.
accounts-default-set-stopped = { $count ->
    [one] Neuer Standard für { $provider }: { $name }. { $count } Codex-Runde wurde gestoppt.
   *[other] Neuer Standard für { $provider }: { $name }. { $count } Codex-Runden wurden gestoppt.
}
accounts-failed = Das hat nicht funktioniert.

## A login under way

accounts-open-login-page = Anmeldeseite öffnen
accounts-copy-url = URL kopieren
accounts-login-page = 1. Öffnen Sie die Anmeldeseite und melden Sie sich an.
accounts-login-enter-code = 2. Geben Sie diesen Code auf der Seite ein.
accounts-login-paste-code = 2. Fügen Sie den Code ein, den die Seite nach der Anmeldung anzeigt.
accounts-code = Code
accounts-send-code = Senden
accounts-login-waiting = Warten auf den Abschluss der Anmeldung …
accounts-cancel-login = Abbrechen

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Konto für { $provider } hinzufügen
accounts-add-api-title = API-Verbindung registrieren
accounts-add-saved-on = Wird auf { $machine } gespeichert
accounts-add-done = { $detail } hinzugefügt
accounts-step-page = Anmeldeseite öffnen und anmelden
accounts-step-google = Mit dem Google-Konto anmelden
accounts-step-enter-code = Diesen Code auf der Seite eingeben
accounts-step-paste-code = Den Code einfügen, den die Seite nach der Anmeldung anzeigt
accounts-step-paste-code-google = Den Autorisierungscode einfügen, den die Seite anzeigt
accounts-step-wait = Auf den Abschluss der Anmeldung warten
accounts-login-starting = Anmeldung wird gestartet …
accounts-login-again = Neu beginnen
accounts-login-not-started = Die Anmeldung konnte nicht gestartet werden.
accounts-code-refused = Der Code wurde nicht akzeptiert.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL einer Anthropic-kompatiblen API
accounts-api-model = Modellname
accounts-api-context = Kontext (optional)
accounts-api-key = API-Schlüssel
accounts-api-key-note = Wird nur auf diesem Arbeitsserver gespeichert, nicht auf dem Gasho-Server.
accounts-api-key-show = Schlüssel anzeigen
accounts-api-key-hide = Schlüssel ausblenden
accounts-api-name-wrong = Der Name muss 1–{ $max } Zeichen lang sein und darf keine Steuerzeichen enthalten.
accounts-api-model-wrong = Der Modellname muss 1–{ $max } Zeichen lang sein und darf keine Steuerzeichen enthalten.
accounts-api-context-wrong = Der Kontext muss 1–{ $max } Tokens umfassen.
accounts-api-key-wrong = Der API-Schlüssel muss eine Zeile mit 1–{ $max } Bytes sein, ohne Leerzeichen und Steuerzeichen.
accounts-api-url-wrong = Die URL ist ungültig.
accounts-api-url-scheme = Die URL muss mit https:// oder http:// beginnen.
accounts-api-url-login = Die URL darf weder Benutzernamen noch Passwort enthalten.
accounts-api-url-far = Eine http-URL funktioniert nur für diesen Rechner, private Adressen und Tailscale-Adressen. Für alles andere bitte https verwenden.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Konto wechseln
accounts-switch-about = Pausiert diese Sitzung und setzt dieselbe Unterhaltung mit dem gewählten Konto fort. Der Prompt-Cache geht verloren. Die nächste Antwort dauert deshalb länger und verbraucht mehr von Ihrem Limit.
accounts-switch-about-paused = Diese Sitzung ist pausiert. Beim nächsten Fortsetzen verwendet sie das gewählte Konto.
accounts-switch-current = Aktuelles Konto: { $name }
accounts-switch-run = Wechseln
accounts-switch-running = Wird gewechselt …
accounts-switch-failed = Das Konto konnte nicht gewechselt werden.
accounts-switch-not-claude = Das Konto lässt sich nur in Sitzungen mit Claude Code wechseln.
accounts-switch-api-stays = Eine Unterhaltung über eine API-Verbindung kann nicht zu einem anderen Konto wechseln (damit ihr Inhalt nicht an einen anderen Dienst gesendet wird).
accounts-switch-in-turn = Während einer Runde kann das Konto nicht gewechselt werden. Bitte erst wechseln, wenn die Sitzung eingabebereit ist.
accounts-switch-input-waits = Ein Prompt wartet noch auf das Senden. Bitte erst wechseln, wenn er gesendet und die Sitzung eingabebereit ist.
accounts-switch-background = Im Hintergrund läuft noch Arbeit. Bitte erst wechseln, wenn sie fertig oder gestoppt ist.
accounts-switch-no-target = Es gibt kein Konto, zu dem gewechselt werden kann. Bitte auf der Seite „Konten“ anmelden.
