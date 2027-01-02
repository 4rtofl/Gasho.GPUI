# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orchestrierung

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Diese Sitzung wird zum Orchestrator: Sie delegiert Arbeit an Sitzungen anderer Agenten und Modelle und führt deren Ergebnisse zusammen.
orchestration-commander-model = Modell des Orchestrators
orchestration-launch = Mit Orchestrierung starten …

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } von { $agent }
orchestration-limit-of-account = { $limit } von { $agent } ({ $account })
orchestration-limit-of-model = Limit für { $model }
orchestration-reached = { $limit } erreicht.
orchestration-used = { $limit } zu { $percent }% ausgeschöpft.
orchestration-near = { $limit } fast erreicht.
orchestration-as-reached = { $limit } war erreicht
orchestration-as-used = { $limit } war zu { $percent }% ausgeschöpft
orchestration-as-near = { $limit } war fast erreicht
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Inzwischen wurde es zurückgesetzt.
orchestration-stays-once-usable = Sobald das Modell wieder verfügbar ist, können Sie diese Unterhaltung fortsetzen
orchestration-stays-after-reset = Nach dem Zurücksetzen können Sie diese Unterhaltung fortsetzen
orchestration-stays = Sie können diese Unterhaltung wie bisher fortsetzen
orchestration-not-switched = „Nicht wechseln“: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Übergabe der Orchestrierung
orchestration-handoff-about = „Übergeben“ macht das ausgewählte Modell zum neuen Orchestrator. Es übernimmt den Stand der Schritte und die laufende Arbeit und macht damit weiter. Diese Unterhaltung bleibt erhalten.
orchestration-handoff-none = Derzeit kann kein Modell übernehmen: Alle sind entweder nicht verfügbar oder haben ihr Limit fast erreicht. Diese Unterhaltung bleibt erhalten.
orchestration-handoff-best = Empfohlen
orchestration-handoff-keep = Nicht wechseln
orchestration-handoff-go = Übergeben
orchestration-handoff-going = Wird übergeben …
orchestration-handoff-failed = Das hat nicht geklappt. Bitte erneut versuchen.
orchestration-handoff-notice = Übergabe von „{ $session }“: { $says }
orchestration-rerouted = Von { $from } zu { $to } gewechselt
orchestration-trust = Vertrauen in den Ordner
orchestration-trust-asks = Diesem Ordner vertrauen und „{ $name }“ starten?
orchestration-trust-about = Wenn Sie dem Ordner vertrauen, kann Claude Code darin Dateien lesen und schreiben und Befehle ausführen. Einstellungen und Hooks im Ordner können ohne Rückfrage ausgeführt werden. Claude Code merkt sich Ihre Entscheidung und fragt nicht erneut.
orchestration-trust-changed = Die Warnungen von Claude Code haben sich geändert, daher wird dem Ordner noch nicht vertraut. Prüfen Sie die neuen Warnungen und antworten Sie erneut.
orchestration-trust-refusing = „Nicht vertrauen“: Die Aufgabe startet nicht, und der Orchestrator erfährt davon
orchestration-trust-refuse = Nicht vertrauen
orchestration-trust-go = Vertrauen und starten
orchestration-trust-going = Wird gestartet …
orchestration-trust-notice = Vertrauen in den Ordner von „{ $name }“: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } ist nicht installiert
orchestration-logged-out = Nicht bei { $agent } angemeldet
orchestration-untold = Der Status von { $agent } konnte nicht geprüft werden
orchestration-no-account = Diese API-Verbindung gibt es nicht

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } Rolle · { $changed }
   *[other] { $count } Rollen · { $changed }
}
orchestration-value-built-in = integrierter Standard
orchestration-value-changed = geändert
orchestration-needs-update = Update erforderlich
orchestration-old-hub = Dafür ist ein Gasho-Server (gasho-hub) nötig, der diese Einstellungen speichern kann. Nach einem Update von gasho-hub können Sie sie hier ändern.
orchestration-old-daemon = Kein Arbeitsserver hat einen gasho-daemon, der diese Einstellungen unterstützt. Nach einem Update von gasho-daemon können Sie sie hier ändern.
orchestration-not-saved-yet = Was hier angezeigt wird, ist noch nicht gespeichert. Ihre anderen Geräte und gasho-daemon verwenden weiterhin die bisherigen Einstellungen.
orchestration-not-kept = Speichern fehlgeschlagen: { $why }
orchestration-discard = Änderungen verwerfen
orchestration-save-again = Erneut speichern
orchestration-reset = Auf Standard zurücksetzen
orchestration-reset-ask = Alle Einstellungen der Orchestrierung löschen und zum integrierten Standard zurückkehren? Auch die hinzugefügten Rollen und die bearbeiteten Stärken werden gelöscht.
orchestration-reset-confirm = Auf integrierten Standard zurücksetzen

## Its orchestrator

orchestration-commander = Orchestrator
orchestration-commander-about = Das Modell, das zuerst ausgewählt ist, wenn Sie beim Starten einer Sitzung „Orchestrierung“ einschalten
orchestration-commander-none = Nicht festgelegt (beim Starten wählen)
orchestration-own-model = Standardmodell
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (API-Verbindung)
orchestration-api-of = API-Verbindung für { $agent }

## Its roles

orchestration-roles = Modelle für die Rollen
orchestration-roles-about = Die Rollen für die Arbeit, die der Orchestrator delegiert. Von oben gesehen übernimmt der erste verfügbare Kandidat die Rolle. Gleich auf allen Geräten.
orchestration-role = Rolle
orchestration-role-model = Modell
orchestration-role-and-model = Rolle und Modell
orchestration-role-own = Eigene
orchestration-role-changed = Geändert
orchestration-role-no-model = Derzeit ist kein Modell verfügbar
orchestration-role-others = +{ $count } weitere
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon liest die Modellliste von { $agent } ein, sobald { $agent } zum ersten Mal Arbeit erhält
orchestration-unread-short = Noch unklar, ob verfügbar
orchestration-role-reset = Diese Rolle zurücksetzen
orchestration-role-delete = Diese Rolle löschen
orchestration-candidate-add = Modell hinzufügen …
orchestration-candidate-remove = Aus den Kandidaten entfernen
orchestration-role-new = Rolle hinzufügen
orchestration-role-new-name = Name der Rolle (z. B. Übersetzung)
orchestration-role-new-model = Modell …
orchestration-role-new-add = Hinzufügen
orchestration-role-no-name = Bitte einen Namen für die Rolle eingeben.
orchestration-role-there = „{ $name }“ gibt es bereits.
orchestration-role-pick-model = Bitte ein Modell für die Rolle auswählen.
orchestration-role-too-many = Insgesamt können höchstens { $max } Rollen geändert oder hinzugefügt werden.

## The Effort of a role

orchestration-effort-recommended = Empfohlen
orchestration-effort-recommended-of = Empfohlen ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Festgelegt
orchestration-effort-as-role = Wie bei der Rolle
orchestration-effort-fixed-about = Läuft immer mit dieser Stufe, egal wie der Orchestrator entscheidet. Hat das Modell sie nicht, wird eine naheliegende Stufe verwendet.
orchestration-effort-about = Der Orchestrator entscheidet je nachdem, wie schwierig die Arbeit ist.
orchestration-effort-usual-about = Normalerweise { $usual }. Der Orchestrator kann die Stufe an die Arbeit anpassen.
orchestration-effort-range-about = Normalerweise { $usual }, bei schwieriger Arbeit { $hard }. Der Orchestrator kann die Stufe ändern.

## What the models are good at

orchestration-models = Stärken der Modelle
orchestration-models-about = Der Orchestrator liest sie, wenn er ein Modell für die Arbeit auswählt. Gleich auf allen Geräten.
orchestration-models-others = Andere Modelle ({ $count })
orchestration-models-none = Noch keine Stärken eingetragen
orchestration-tags = Stärken (durch Kommas getrennt)
orchestration-tags-example = Beispiel: schnell, Recherche
orchestration-tags-too-many = Es können höchstens { $max } Stärken eingegeben werden.
orchestration-tag-too-long = Jede Stärke darf höchstens { $max } Zeichen lang sein.
orchestration-note = Notizen
orchestration-note-example = Beispiel: Gut bei Reviews von Rust-Code
orchestration-model-reset = Auf Standard zurücksetzen
orchestration-model-clear = Leeren

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Wenn ein Limit fast erreicht ist
orchestration-limits-about = Wie viel von einem Limit verbraucht sein darf, bevor die Arbeit an ein anderes Modell geht, statt am Limit zu stoppen. Delegierte Arbeit wechselt automatisch, beim Orchestrator werden Sie vorher gefragt. Gleich auf allen Geräten.
orchestration-limits-worker = Delegierte Arbeit
orchestration-limits-worker-about = Ab diesem Anteil geht die Arbeit automatisch an den nächsten Kandidaten der Rolle
orchestration-limits-commander-about = Ab diesem Anteil werden Sie in der Unterhaltung gefragt, ob an ein anderes Modell übergeben werden soll
orchestration-limits-default = { $share }% (Standard)
