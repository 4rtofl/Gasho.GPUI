# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Sledovat
senju-level-operate = Ovládat
senju-level-use = Používat
senju-level-view-note = Pořizuje snímky obrazovky a přibližuje je
senju-level-operate-note = Kliká, píše, posouvá apod. (zahrnuje i sledování)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Povolení k obrazovce
senju-ask-view = Sledovat obrazovku zařízení { $device }
senju-ask-operate = Ovládat obrazovku zařízení { $device }
senju-ask-use = Používat obrazovku zařízení { $device }
senju-ask-operate-note = Ovládání zahrnuje i sledování.
senju-ask-held = Obrazovku teď ovládá relace „{ $session }“. Když ovládání přesunete do této relace, tamta o něj přijde.
senju-answer-once = Jen tentokrát
senju-answer-once-tip = Povolí to jen pro tentokrát
senju-answer-session = Pro tuto relaci
senju-answer-session-view-tip = Sledovat obrazovku po zbytek této relace
senju-answer-session-operate-tip = Ovládat obrazovku po zbytek této relace
senju-answer-session-use-tip = Používat obrazovku po zbytek této relace
senju-answer-move = Přesunout do této relace
senju-answer-move-tip = Přesune ovládání do této relace
senju-ask-refuse = Zamítnout
senju-ask-refuse-tip = Zamítne žádost a v této relaci se už nezeptá. { $agent } dostane i to, co k tomu napíšete.

## What a session is allowed, on its card on the home

senju-revoke = Odvolat
senju-grant = Povolit obrazovku
senju-not-revoked = Odvolání se nezdařilo.
senju-connection-lost = Spojení se přerušilo, takže výsledek není známý.

## The dialog that allows a session a screen

senju-grant-heading = Povolit obrazovku
senju-grant-note = Umožní této relaci až do jejího konce používat obrazovku vybraného zařízení. Povolení můžete kdykoli odvolat u relace na obrazovce Domů.
senju-grant-device = Zařízení
senju-grant-no-device = Není tu žádné zařízení se Senju.
senju-grant-device-off = Zařízení je nastavené na „{ $policy }“
senju-grant-level = Co smí dělat
senju-grant-moves = Obrazovku teď ovládá relace „{ $session }“. Pokud to povolíte, ovládání se přesune do této relace.
senju-grant-confirm = Povolit
senju-grant-move = Přesunout z relace { $session }
senju-not-granted = Povolení se nezdařilo.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Zastaveno
senju-needs-human = Vyžaduje zásah u zařízení
senju-stopped-note = Přepínač zastavení je zapnutý. Všechna volání nástrojů pro obrazovku se odmítají a dřívější povolení už neplatí.
senju-operator = Ovládá relace: { $session }
senju-policy-heading = Co je relacím povoleno
senju-policy-off = Nepovolit
senju-policy-off-note = Obrazovku nemůže používat žádná relace a žádná se ani nezeptá
senju-policy-ask = Vždy se ptát
senju-policy-ask-note = V každé relaci se ptá na sledování i na ovládání
senju-policy-view = Povolit sledování
senju-policy-view-note = Sledování povolí bez ptaní, na ovládání se zeptá
senju-policy-operate = Povolit ovládání
senju-policy-operate-note = Sledování i ovládání povolí bez ptaní
