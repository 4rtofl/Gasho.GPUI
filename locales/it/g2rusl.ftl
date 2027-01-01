# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

g2rusl-show-words = Mostra come testo
g2rusl-hide-words = Nascondi testo
g2rusl-copy = Copia G2RUSL
g2rusl-stopped = Impossibile continuare con questo valore. { $why }
g2rusl-guess = Valore ipotetico
g2rusl-omitted = { $count ->
    [one] { $count } altro
   *[other] Altri { $count }
}
g2rusl-other = Altro
g2rusl-other-answer = Scrivi con parole tue
g2rusl-yes = Sì
g2rusl-no = No
g2rusl-send-text = Messaggio da inviare: { $text }
g2rusl-pull = Trascina: { $label }
g2rusl-sent = Inviato
g2rusl-not-connected = Impossibile inviare: nessuna connessione.
g2rusl-maybe-sent = Il messaggio potrebbe non essere arrivato. Se non è nella conversazione, invialo di nuovo.
g2rusl-refused-shell = Un messaggio che inizia con “!” viene eseguito come comando della shell, quindi una scheda non può inviarlo.
g2rusl-refused-command = Un messaggio che inizia con “/” viene eseguito come comando dell’agente, quindi una scheda non può inviarlo.
g2rusl-refused-file = L’agente legge il file o l’elemento il cui nome segue “@”, quindi una scheda non può inviare il messaggio.
g2rusl-pr-not-here = Su questo server di lavoro non è possibile leggere lo stato attuale della PR.
g2rusl-pr-not-connected = Impossibile leggere lo stato attuale della PR: nessuna connessione.
g2rusl-pr-missing = La PR non è stata trovata.
g2rusl-pr-unread = Impossibile leggere lo stato attuale della PR. { $why }
g2rusl-pr-failed = Impossibile leggere lo stato attuale della PR. Nuovo tentativo tra un minuto.
g2rusl-unheard = Non è stato possibile riprodurre il suono. { $why }
g2rusl-sound-no-answer = Il dispositivo di uscita audio non risponde.
g2rusl-stop-steps = Troppi calcoli (passaggi al massimo: { $most }).
g2rusl-stop-calls = Le espressioni sono troppo annidate.
g2rusl-stop-range = range( ) può creare al massimo { $most } elementi.
g2rusl-stop-scan = { ".scan( )" } può ripetere al massimo { $most } volte.
g2rusl-stop-unit = Un’unità è troppo lunga (caratteri al massimo: { $most }).
g2rusl-stop-nesting = I valori sono troppo annidati (livelli al massimo: { $most }).
g2rusl-stop-text = Troppo testo da mostrare (al massimo { $most } KB in tutto).
g2rusl-stop-parts = Troppi elementi (al massimo { $most }).
g2rusl-stop-part-calls = Le funzioni che restituiscono elementi vengono chiamate troppe volte (al massimo { $most }).
g2rusl-stop-sends = Troppi pulsanti che inviano alla conversazione (al massimo { $most }).
g2rusl-stop-bounds = Un intervallo è troppo ampio (al massimo da -{ $most } a { $most }).
g2rusl-stop-shared-input = A “{ $name }” sono collegati due elementi.
g2rusl-stop-shapes = Troppe forme in un disegno (al massimo { $most }).
g2rusl-stop-sound = Il suono è troppo lungo (note al massimo: { $notes }, secondi: { $seconds }).
