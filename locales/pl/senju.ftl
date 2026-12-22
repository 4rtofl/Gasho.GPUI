# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Podgląd
senju-level-operate = Sterowanie
senju-level-use = Użycie
senju-level-view-note = Robi zrzuty ekranu i je powiększa
senju-level-operate-note = Klika, pisze, przewija itp. (obejmuje podgląd)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Dostęp do ekranu
senju-ask-view = Podgląd ekranu { $device }
senju-ask-operate = Sterowanie ekranem { $device }
senju-ask-use = Użycie ekranu { $device }
senju-ask-operate-note = Sterowanie obejmuje podgląd.
senju-ask-held = Teraz steruje „{ $session }”. Jeśli przeniesiesz sterowanie do tej sesji, tamta je utraci.
senju-answer-once = Tylko tym razem
senju-answer-once-tip = Zezwala tylko ten jeden raz
senju-answer-session = Na czas tej sesji
senju-answer-session-view-tip = Podgląd ekranu do końca tej sesji
senju-answer-session-operate-tip = Sterowanie ekranem do końca tej sesji
senju-answer-session-use-tip = Użycie ekranu do końca tej sesji
senju-answer-move = Przenieś do tej sesji
senju-answer-move-tip = Przenosi sterowanie do tej sesji
senju-ask-refuse = Odmów
senju-ask-refuse-tip = Odmawia i nie pyta ponownie w tej sesji. Dopisany przez Ciebie tekst trafi do { $agent }.

## What a session is allowed, on its card on the home

senju-revoke = Cofnij zgodę
senju-grant = Udostępnij ekran
senju-not-revoked = Nie udało się cofnąć zgody.
senju-connection-lost = Utracono połączenie, więc wynik jest nieznany.

## The dialog that allows a session a screen

senju-grant-heading = Udostępnij ekran
senju-grant-note = Pozwala tej sesji aż do jej końca używać ekranu wybranego urządzenia. Zgodę możesz w każdej chwili cofnąć na kafelku tej sesji.
senju-grant-device = Urządzenie
senju-grant-no-device = Nie ma urządzeń z Senju.
senju-grant-device-off = Ustawienie urządzenia: „{ $policy }”
senju-grant-level = Co może robić
senju-grant-moves = Teraz steruje „{ $session }”. Jeśli zezwolisz, sterowanie przejdzie do tej sesji.
senju-grant-confirm = Zezwól
senju-grant-move = Przenieś z { $session }
senju-not-granted = Nie udało się zezwolić.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Zatrzymano
senju-needs-human = Wymaga działania przy urządzeniu
senju-stopped-note = Przełącznik zatrzymania jest włączony. Wszystkie wywołania narzędzi ekranu są odrzucane, a udzielone zgody cofnięto.
senju-operator = Steruje sesja: { $session }
senju-policy-heading = Na co zezwalać sesjom
senju-policy-off = Nie zezwalaj
senju-policy-off-note = Żadna sesja nie może z niego korzystać ani o to prosić
senju-policy-ask = Zawsze pytaj
senju-policy-ask-note = Pyta w każdej sesji, i o podgląd, i o sterowanie
senju-policy-view = Zezwalaj na podgląd
senju-policy-view-note = Zezwala na podgląd bez pytania, a o sterowanie pyta
senju-policy-operate = Zezwalaj na sterowanie
senju-policy-operate-note = Zezwala bez pytania na podgląd i sterowanie
