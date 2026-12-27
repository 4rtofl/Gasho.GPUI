# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 ore
usage-week = Settimana
usage-model-week = Settimana { $model }
usage-limit = Limite
usage-span-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minuti
}
usage-span-hours = { $count ->
    [one] { $count } ora
   *[other] { $count } ore
}
usage-span-days = { $count ->
    [one] { $count } giorno
   *[other] { $count } giorni
}

## The limits' names where there is room

usage-five-hour-limit = Limite di 5 ore
usage-week-limit = Limite settimanale
usage-week-limit-all = Limite settimanale (tutti i modelli)
usage-week-limit-of = Limite settimanale ({ $name })
usage-five-hour-limit-of = Limite di 5 ore ({ $name })
usage-plan-limit = Limite di utilizzo
usage-span-limit = Limite ({ $span })
usage-span-limit-of = Limite ({ $span }, { $name })

## When a limit starts again

usage-reset-done = Reset effettuato
usage-reset-at = Reset: { $time }
usage-reset-on = Reset: { $weekday } { $date }, { $time }
usage-reset-in = tra { $time }
usage-reset-until = reset { $time }
usage-week-day = Oggi: giorno { $day } di 7

## The footer

usage-reconnecting = Riconnessione in corso…
usage-connected-tip = Connessione al server Gasho attiva
usage-reconnecting-tip = Riconnessione al server Gasho in corso
usage-context = Contesto
usage-machine-memory = Memoria { $machine }
usage-memory-unsupported = Non supportata

## The details the footer opens on

usage-memory-of = Memoria di { $machine }
usage-context-tokens = { $used } / { $size } token
usage-from-reply = Dati dell’ultima risposta ({ $when })
usage-from-claude = Dati letti da Claude.ai ({ $when })
usage-from-agy = Dati letti da agy usage ({ $when })
usage-from-codex = Dati ricevuti da Codex ({ $when })
usage-from-codex-plan = Dati ricevuti da Codex, piano { $plan } ({ $when })
usage-offline = Il server di lavoro è offline. Vengono mostrati gli ultimi valori ricevuti.
usage-reading = Lettura dei limiti di utilizzo in corso…
usage-reading-models = Lettura del limite settimanale di ogni modello in corso…
usage-none-yet = Con un piano Claude.ai, i limiti di utilizzo compaiono dopo la prima risposta.
usage-no-plan = Claude Code su questo server di lavoro non usa un piano Claude.ai, quindi non ci sono limiti di utilizzo.
usage-models-by-login = Con l’accesso di Claude Code su questo server di lavoro non si può leggere il limite settimanale di ogni modello.
usage-models-outdated = La versione di gasho-daemon su questo server di lavoro è troppo vecchia per leggere il limite settimanale di ogni modello.
usage-models-not-shown = { $problem } Impossibile mostrare il limite settimanale di ogni modello.
usage-read-again = Riprova

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = Non è possibile scrivere nel database (hub.db) da { $since } (ultimo errore: { $last }). Le schermate continuano ad aggiornarsi e puoi continuare a lavorare, ma nel frattempo eventi, notifiche e azioni non vengono registrati. Verifica lo spazio libero su disco sulla macchina del server Gasho e se si può scrivere in hub.db. { $error }
