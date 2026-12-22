# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = Cuentas
accounts-note = Las cuentas de cada servidor de trabajo: Claude Code, Codex, Antigravity y conexiones de API.
accounts-note-two-agents = Las cuentas de Claude Code y Codex de cada servidor de trabajo.
accounts-no-machines = Aún no hay servidores de trabajo.
accounts-awaiting-machines = Esperando la lista de servidores de trabajo…
accounts-no-agents = No se encontró Claude Code ni Codex.
accounts-agents-untold = Este gasho-daemon no informa del estado de sus agentes.
accounts-daemon-too-old = Este gasho-daemon no permite iniciar sesión ni cambiar de cuenta en esta pantalla. Actualízalo para poder hacerlo.
accounts-log-in-by-command = Para iniciar sesión, ejecuta este comando en el servidor de trabajo.
accounts-none = No hay cuentas.
accounts-none-add = No hay cuentas. Añade una con +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = Conexión de API
accounts-how-claude = Inicia sesión en el navegador y pega un código
accounts-how-codex = Escribe un código de dispositivo en el navegador
accounts-how-antigravity = Inicia sesión con Google y pega un código
accounts-how-api = Registra una URL, un modelo y una clave de API

## An account

accounts-home = Cuenta ya existente en este equipo
accounts-no-address = Cuenta con dirección desconocida
accounts-this-one = esta cuenta
accounts-state-ready = Disponible
accounts-state-logged-out = No has iniciado sesión
accounts-state-unchecked = No se pudo comprobar su estado
accounts-state-unknown = Estado desconocido
accounts-no-limits = Sin límites de uso: no es un plan de Claude.ai
accounts-reading-usage = Cargando el uso…

## The buttons of the list

accounts-add = Añadir cuenta
accounts-log-in = Iniciar sesión
accounts-log-out = Cerrar sesión
accounts-make-default = Usar por defecto

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] Hay { $count } turno de Codex en curso. Al cambiar, Codex se reinicia y ese turno se detiene. ¿Cambiar de todos modos?
   *[other] Hay { $count } turnos de Codex en curso. Al cambiar, Codex se reinicia y esos turnos se detienen. ¿Cambiar de todos modos?
}
accounts-ask-log-out = ¿Cerrar sesión en { $name }?
accounts-ask-log-out-default = ¿Cerrar sesión en { $name }? Es la cuenta por defecto, así que se volverá a usar por defecto la cuenta ya existente en este equipo.
accounts-ask-log-out-of = ¿Cerrar sesión en { $name } ({ $provider })?
accounts-ask-log-out-in-use = Las sesiones de abajo usan { $name }. Si cierras sesión en esa cuenta, no podrán continuar con ella. ¿Cerrar sesión de todos modos?
accounts-ask-remove-api = ¿Quitar la conexión de API “{ $name }”? Su clave también se eliminará de este equipo.
accounts-ask-remove-api-in-use = Las sesiones de abajo usan la conexión de API “{ $name }”. Si la quitas, no podrán continuar con ella. ¿Quitarla de todos modos?
accounts-switch-now = Detener y cambiar
accounts-log-out-now = Cerrar sesión
accounts-remove-now = Quitar

## What was done, under the accounts

accounts-logged-in = Has iniciado sesión.
accounts-logged-out = Has cerrado sesión en { $name }.
accounts-removed = Se quitó { $name }.
accounts-added = Se añadió { $name }.
accounts-cvp-on = Se activó CVP para { $name }. Las sesiones de Opus, Sonnet y Mythos de esta cuenta muestran “CVP” junto al nombre del modelo.
accounts-cvp-off = Se desactivó CVP para { $name }.
accounts-switched = Se cambió a { $name }. Las sesiones nuevas usarán esta cuenta.
accounts-switched-stopped = { $count ->
    [one] Se cambió a { $name }. Se detuvo { $count } turno de Codex.
   *[other] Se cambió a { $name }. Se detuvieron { $count } turnos de Codex.
}
accounts-default-set = { $name } es ahora la cuenta por defecto de { $provider }. Las sesiones nuevas la usarán.
accounts-default-set-stopped = { $count ->
    [one] { $name } es ahora la cuenta por defecto de { $provider }. Se detuvo { $count } turno de Codex.
   *[other] { $name } es ahora la cuenta por defecto de { $provider }. Se detuvieron { $count } turnos de Codex.
}
accounts-failed = No funcionó.

## A login under way

accounts-open-login-page = Abrir página de acceso
accounts-copy-url = Copiar URL
accounts-login-page = 1. Abre la página de acceso e inicia sesión.
accounts-login-enter-code = 2. Escribe este código en la página.
accounts-login-paste-code = 2. Pega el código que muestra la página después de iniciar sesión.
accounts-code = Código
accounts-send-code = Enviar
accounts-login-waiting = Esperando a que inicies sesión…
accounts-cancel-login = Cancelar

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

accounts-add-title = Añadir una cuenta de { $provider }
accounts-add-api-title = Registrar una conexión de API
accounts-add-saved-on = Se guardará en { $machine }
accounts-add-done = Se añadió { $detail }
accounts-step-page = Abre la página de acceso e inicia sesión
accounts-step-google = Inicia sesión con tu cuenta de Google
accounts-step-enter-code = Escribe este código en la página
accounts-step-paste-code = Pega el código que muestra la página después de iniciar sesión
accounts-step-paste-code-google = Pega el código de autorización que muestra la página
accounts-step-wait = Espera a que termine el inicio de sesión
accounts-login-starting = Preparando el inicio de sesión…
accounts-login-again = Empezar de nuevo
accounts-login-not-started = No se pudo preparar el inicio de sesión.
accounts-code-refused = El código no funcionó.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = URL de una API compatible con Anthropic
accounts-api-model = Nombre del modelo
accounts-api-context = Contexto (opcional)
accounts-api-key = Clave de API
accounts-api-key-note = Solo se guarda en este servidor de trabajo. El servidor de Gasho no la conserva.
accounts-api-key-show = Mostrar clave
accounts-api-key-hide = Ocultar clave
accounts-api-name-wrong = El nombre debe tener entre 1 y { $max } caracteres, sin caracteres de control.
accounts-api-model-wrong = El nombre del modelo debe tener entre 1 y { $max } caracteres, sin caracteres de control.
accounts-api-context-wrong = El contexto debe tener entre 1 y { $max } tokens.
accounts-api-key-wrong = La clave de API debe ser una sola línea de entre 1 y { $max } bytes, sin espacios ni caracteres de control.
accounts-api-url-wrong = La URL no es válida.
accounts-api-url-scheme = La URL debe empezar por https:// o http://.
accounts-api-url-login = La URL no puede contener un nombre de usuario ni una contraseña.
accounts-api-url-far = Las URL http solo sirven para este equipo, una dirección privada o una dirección de Tailscale. Para todo lo demás, usa https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = Cambiar de cuenta
accounts-switch-about = Pausa esta sesión y reanuda la misma conversación con la cuenta que elijas. Se pierde la caché del prompt, así que la próxima respuesta tardará más y consumirá más de tu límite.
accounts-switch-about-paused = Esta sesión está en pausa. Cuando se reanude, usará la cuenta que elijas.
accounts-switch-current = Cuenta actual: { $name }
accounts-switch-run = Cambiar
accounts-switch-running = Cambiando…
accounts-switch-failed = No se pudo cambiar de cuenta.
accounts-switch-not-claude = Solo las sesiones de Claude Code pueden cambiar de cuenta.
accounts-switch-api-stays = Una conversación con una conexión de API no puede pasar a otra cuenta (para que su contenido no se envíe a otro servicio).
accounts-switch-in-turn = No puedes cambiar de cuenta durante un turno. Hazlo cuando la sesión esté lista para seguir.
accounts-switch-input-waits = Hay un prompt esperando su turno para enviarse. Cambia de cuenta cuando se haya enviado y la sesión esté lista para seguir.
accounts-switch-background = Hay trabajo en segundo plano. Cambia de cuenta cuando termine o cuando lo detengas.
accounts-switch-no-target = No hay otra cuenta a la que cambiar. Inicia sesión en la pantalla Cuentas.
