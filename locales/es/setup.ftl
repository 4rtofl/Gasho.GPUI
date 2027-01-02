# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Empezar
setup-method = Método de configuración
setup-method-note = Puedes hacer la configuración de servidores en cualquier momento.
setup-quick = Configuración rápida
setup-quick-note-mac = Configura Gasho en este Mac.
setup-quick-note-pc = Configura Gasho en este PC.
setup-servers = Configuración de servidores
setup-servers-note = Se conecta a tus servidores por SSH y configura Gasho en ellos.
setup-have-server = ¿Ya tienes un servidor de Gasho?
setup-daemon-stopped = Daemon no está en ejecución
setup-daemon-not-ready = No se pudo preparar Daemon.
setup-back = Volver a la configuración

## The machines

setup-step-machines = Equipos
setup-step-software = Otro software
setup-machines-title = Equipos donde ejecutar agentes
setup-machines-note = Añade por SSH los equipos en los que trabajarán tus agentes.
setup-machines-none = No se encontró ningún equipo al que te hayas conectado antes.
setup-machine-add = Añadir un equipo
setup-os-unknown = SO desconocido
setup-connecting = Conectando
setup-ssh-unreachable = No se puede conectar con { $host }. Comprueba la dirección y que el servidor SSH esté en ejecución.
setup-next = Siguiente

## Adding a machine

setup-add-title = Añadir un equipo
setup-add-name = Nombre visible
setup-add-host = Nombre de host
setup-add-more = Ajustes avanzados
setup-add-port = Puerto (opcional)
setup-add = Añadir
setup-add-required = Escribe un nombre visible y un nombre de host.
setup-port-invalid = Escribe un número de puerto del 1 al 65535.
setup-add-already = Ya has añadido { $host }.

## Editing how a machine is connected to

setup-edit = Editar conexión
setup-edit-user = Nombre de usuario
setup-edit-address = Dirección del equipo
setup-edit-port = Puerto
setup-edit-rejoins = Al guardar, se vuelve a conectar con los datos nuevos.
setup-edit-required = Escribe un nombre de usuario y la dirección del equipo.
setup-edit-listed = { $host } ya está en la lista.

## Connecting to a machine

setup-connect-title = Conectar con el equipo
setup-ssh-going = Conectando por SSH…
setup-trust = Es la primera vez que te conectas a este equipo. Comprueba su huella digital. ¿Continuar con la conexión?
setup-trust-yes = Sí
setup-trust-no = No
setup-checking = Comprobando
setup-print-write = Escribir la huella digital
setup-print-label = Huella digital obtenida en el equipo
setup-print-match = Comparar y conectar
setup-print-required = Escribe la huella digital.
setup-print-differs = Las huellas digitales no coinciden.
setup-password = Contraseña
setup-connect = Conectar
setup-password-required = Escribe la contraseña.
setup-password-wrong = La contraseña no es correcta. Escríbela de nuevo.
setup-refused = No se pudo conectar con una clave SSH y el equipo no permite contraseñas.
setup-refused-mac = Registra la clave pública de este Mac en el equipo y vuelve a conectar.
setup-refused-pc = Registra la clave pública de este PC en el equipo y vuelve a conectar.

## What is to be installed, before it is

setup-confirm-title = Confirmar la instalación
setup-confirm-daemon = Equipos donde instalar Daemon
setup-confirm-daemon-note = Daemon es una app que permanece en ejecución para que Gasho pueda controlar los agentes.
setup-confirm-windows = Daemon no se puede instalar por SSH en equipos con Windows.
setup-relay = Servidor de retransmisión
setup-relay-note = Gasho necesita un servidor de retransmisión que reúna los Daemons.
setup-relay-windows = En un equipo con Windows, el servidor de retransmisión lo instalas tú. Abre este archivo en el equipo elegido. Para que se conecten otros equipos, permite en él el puerto TCP 7742 en el Firewall de Windows.
setup-relay-windows-off = El servidor de retransmisión no está en marcha en { $machine }. Abre en ese equipo el archivo descargado y vuelve a intentarlo.
setup-relay-best = Recomendado
setup-relay-find = Buscar equipos
setup-relay-none = No se encontró ningún equipo.
setup-install = Instalar
setup-terminal-run = Ejecuta este comando en una terminal de { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Instalar otro software
setup-software-none = Necesitas al menos uno de estos agentes: Claude Code, Codex, Antigravity o Qwen Code.
setup-install-all = Instalar en todos
setup-login = Iniciar sesión
setup-git-set = Configurar
setup-choose-machine = Elegir un equipo para { $product }
setup-do-install = Instalar en { $machine }
setup-do-login = Iniciar sesión en { $machine }
setup-do-git = Configurar en { $machine }
setup-waiting = En espera
setup-installing = Instalando
setup-failed = Error
setup-logged-in = Sesión iniciada
setup-git-done = Configurado
setup-optional = Opcional
setup-left = { $count ->
    [one] Queda { $count } equipo
   *[other] Quedan { $count } equipos
}
setup-installing-on = Instalando en { $machines }
setup-core-installing = Instalando el servidor de retransmisión y Daemon
setup-not-installed = No se pudo instalar en { $machine }: { $product }
setup-relay-unreachable = No se puede conectar con { $host }. Comprueba la dirección y que el servidor de retransmisión esté en ejecución.
setup-relay-shut-out = El servidor de retransmisión en { $host } no acepta conexiones desde Tailscale. Añade GASHO_ALLOW_NETS=lan,tailscale a ~/.config/gasho/hub.env en esa máquina y reinicia gasho-hub.
setup-relay-another = { $server } no es el servidor de retransmisión elegido. Comprueba la dirección.
setup-daemon-left = No se pudo anular el registro de Daemon en { $machine }. Detén Daemon allí desde una terminal.
setup-open = Abrir Gasho
setup-quick-title-mac = Gasho en este Mac
setup-quick-title-pc = Gasho en este PC
setup-quick-installing-mac = Instalando en este Mac…
setup-quick-installing-pc = Instalando en este PC…
setup-quick-agent = Instalar un agente
setup-quick-failed = { $count ->
    [one] No se pudo instalar { $count } elemento
    [many] No se pudieron instalar { $count } de elementos
   *[other] No se pudieron instalar { $count } elementos
}

## The terms agreed to before a product is installed

setup-terms-title = Instalar { $product }
setup-terms-note = Al instalarlo, aceptas estos términos.
setup-terms-on = Instalar en: { $machines }
setup-terms-use = Términos de uso
setup-terms-commercial = Términos comerciales
setup-terms-consumer = Términos para consumidores
setup-terms-open = Abrir “{ $terms }” ({ $maker })
setup-agree = Aceptar e instalar

## Logging in, and Git

setup-login-title = Iniciar sesión en { $product } ({ $machine })
setup-quick-login = Iniciar sesión en { $product }
setup-login-next = Después iniciarás sesión en { $machines }.
setup-git-title = Configurar Git
setup-git-note = Este nombre y este correo electrónico se registran en tus commits.
setup-git-on = Equipos: { $machines }
setup-git-name = Nombre
setup-git-email = Correo electrónico
setup-git-required = Escribe un nombre y un correo electrónico.
setup-git-email-invalid = Comprueba el formato del correo electrónico.

## The server the person has already

setup-hub-title = Conectar con un servidor de retransmisión
setup-hub-address = Dirección del servidor de retransmisión
setup-hub-required = Escribe la dirección del servidor de retransmisión.
setup-hub-invalid = Comprueba el formato de la dirección.
