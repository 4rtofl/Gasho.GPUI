# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

senju-level-view = Ver
senju-level-operate = Controlar
senju-level-use = Usar
senju-level-view-note = Hace capturas de pantalla y las amplía
senju-level-operate-note = Hace clic, escribe, se desplaza, etc. (incluye ver)
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Permiso de pantalla
senju-ask-view = Ver la pantalla de { $device }
senju-ask-operate = Controlar la pantalla de { $device }
senju-ask-use = Usar la pantalla de { $device }
senju-ask-operate-note = Controlar incluye ver.
senju-ask-held = “{ $session }” tiene ahora el control. Si lo pasas a esta sesión, la otra lo pierde.
senju-answer-once = Solo esta vez
senju-answer-once-tip = Lo permite solo esta vez
senju-answer-session = Durante esta sesión
senju-answer-session-view-tip = Ver la pantalla durante el resto de esta sesión
senju-answer-session-operate-tip = Controlar la pantalla durante el resto de esta sesión
senju-answer-session-use-tip = Usar la pantalla durante el resto de esta sesión
senju-answer-move = Pasar a esta sesión
senju-answer-move-tip = Pasa el control a esta sesión
senju-ask-refuse = Denegar
senju-ask-refuse-tip = Lo deniega y no vuelve a preguntar en esta sesión. { $agent } recibe el texto que añadas.

## What a session is allowed, on its card on the home

senju-revoke = Revocar
senju-grant = Permitir pantalla
senju-not-revoked = No se pudo revocar.
senju-connection-lost = Se perdió la conexión, así que se desconoce el resultado.

## The dialog that allows a session a screen

senju-grant-heading = Permitir usar una pantalla
senju-grant-note = Permite que esta sesión use la pantalla del dispositivo que elijas hasta que la sesión finalice. Puedes revocarlo en cualquier momento en la tarjeta de la sesión.
senju-grant-device = Dispositivo
senju-grant-no-device = No hay dispositivos con Senju.
senju-grant-device-off = El dispositivo está en “{ $policy }”
senju-grant-level = Qué puede hacer
senju-grant-moves = “{ $session }” tiene ahora el control. Si lo permites, el control pasa a esta sesión.
senju-grant-confirm = Permitir
senju-grant-move = Pasar desde { $session }
senju-not-granted = No se pudo permitir.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
senju-stopped = Detenido
senju-needs-human = Requiere tu intervención
senju-stopped-note = El interruptor de parada está activado. Se rechazan todas las llamadas a las herramientas de pantalla y los permisos dados ya no valen.
senju-operator = Sesión con el control: { $session }
senju-policy-heading = Qué se permite a las sesiones
senju-policy-off = No permitir
senju-policy-off-note = Ninguna sesión puede usar la pantalla ni pedirlo
senju-policy-ask = Preguntar siempre
senju-policy-ask-note = Pregunta en cada sesión, tanto para ver como para controlar
senju-policy-view = Permitir ver
senju-policy-view-note = Permite ver sin preguntar y pregunta para controlar
senju-policy-operate = Permitir controlar
senju-policy-operate-note = Permite ver y controlar sin preguntar
