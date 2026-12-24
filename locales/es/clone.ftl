# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Crear una sesión nueva
clone-launch-note = Crea una sesión en un servidor de trabajo. Puedes escribirle desde Gasho.
clone-launch-note-claude = Ejecuta { $command } en un servidor de trabajo. Puedes escribirle desde Gasho y también usarlo desde la app oficial.
clone-launch-no-server = Ningún servidor de trabajo puede crear sesiones. Necesitas uno que esté conectado y pueda abrir terminales para las sesiones (mira la línea sobre terminales en gasho-daemon doctor).
clone-launch-server = Servidor de trabajo
clone-launch-name = Nombre (opcional)
clone-launch-name-claude = Nombre (opcional; se ve en la app oficial)
clone-launch-name-by-codex = Si está vacío, lo pone Codex
clone-launch-name-by-message = Si está vacío, el primer mensaje
clone-launch-name-example = Ejemplo: Estudio de Bobert
clone-launch-agent = Agente
clone-launch-account-default = { $name } (por defecto)
clone-launch-other-folder = Escribir otra carpeta…
clone-launch-folder-example = /home/rg/repos/… (ruta absoluta)
clone-launch-folders-note = La lista incluye las carpetas en las que confía Claude Code y sus carpetas superiores. Si Claude Code aún no confía en una carpeta, se te pregunta si quieres confiar en ella antes de crear la sesión.
clone-launch-folders-note-old = La lista incluye las carpetas en las que Claude Code ya confía. Para usar otra, ejecuta claude en ella una vez desde una terminal y confía en la carpeta.
clone-launch-start = Iniciar
clone-launch-starting = Iniciando… (hasta 30 segundos)
clone-launch-started = Se creó la sesión.
clone-launch-open = Abrir la sesión

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Actualiza gasho-daemon en { $server } a la versión 0.10.0 o posterior para crear carpetas y clonar repositorios.
clone-launch-new-folder = Nueva carpeta
clone-launch-from-github = Clonar desde GitHub
clone-launch-new-folder-name = Nombre de la carpeta que se creará dentro de la seleccionada
clone-launch-make = Crear
clone-launch-making = Creando…
clone-launch-made = Carpeta creada y seleccionada
clone-launch-not-made = No se pudo crear la carpeta.
clone-launch-repo = Repositorio (owner/name o una URL de GitHub)
clone-launch-repo-example = Ejemplo: owner/repo
clone-launch-clone-name = Nombre de la carpeta (opcional; si está vacío, el del repositorio)
clone-launch-clone-name-empty = Escribe un nombre para la carpeta donde se va a clonar.
clone-launch-clone-note = Ejecuta { $command } con la CLI de GitHub en { $server }. Debes haber iniciado sesión en gh. Los repositorios grandes tardan unos minutos.
clone-launch-clone = Clonar
clone-launch-cloning = Clonando…
clone-launch-cloned = Se clonó { $repo }
clone-launch-pick-made = Usar esta carpeta

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code aún no confía en esta carpeta
clone-trust-note = Si confías en ella, Claude Code podrá leer y escribir los archivos de esta carpeta y ejecutar comandos. También se usará la configuración que haya en la carpeta (como los permisos y los hooks de .claude/settings.json). Confía solo en lo que hayas creado tú y en repositorios que conozcas bien. Claude Code recordará tu decisión y no se te volverá a preguntar.
clone-trust-warnings = Advertencias de Claude Code
clone-trust-mcp = Si el .mcp.json de la carpeta incluye servidores MCP, Gasho no los activa (la sesión se crea con ellos desactivados).
clone-trust-start = Confiar e iniciar

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Escribe un nombre de carpeta.
clone-folder-name-spaces = El nombre de la carpeta no puede empezar ni terminar con un espacio.
clone-folder-name-reserved = No se puede usar este nombre.
clone-folder-name-slash = No se puede usar / en el nombre de una carpeta.
clone-folder-name-control = No se pueden usar saltos de línea ni caracteres de control en el nombre de una carpeta.
clone-folder-name-dash = El nombre no puede empezar por “-”.
clone-folder-name-long = El nombre de la carpeta es demasiado largo.
clone-repo-empty = Escribe el repositorio que quieres clonar.
clone-repo-long = El nombre o la URL del repositorio es demasiado largo.
clone-repo-form = Escribe el repositorio como “owner/name” o con su URL de GitHub.
clone-parent-empty = Escribe la carpeta en la que se va a clonar.
clone-parent-not-absolute = Escribe la ruta absoluta de la carpeta en la que se va a clonar.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repositorio que clonar (owner/name o URL)
clone-search-place = Busca o escribe una ruta que empiece por /
clone-search-name = Nombre de la carpeta
clone-step-repo = Repositorio
clone-step-place = Ubicación
clone-step-name = Nombre
clone-step-clone = Clonar
clone-status-cloning = Clonando
clone-status-registering = Añadiendo a la barra lateral
clone-status-done = Completado
clone-status-not-registered = No se pudo añadir

## Its list where no working server can clone

clone-no-server = Ningún servidor de trabajo puede clonar
clone-no-server-note = Necesitas un servidor de trabajo conectado con gasho-daemon 0.10.0 o posterior.
clone-servers = Servidores de trabajo
clone-server-old = gasho-daemon es anterior a 0.10.0

## Its list of the repositories

clone-repos-mine = Tus repositorios de GitHub
clone-repos-loading = Cargando
clone-repos-matching = Repositorios que coinciden
clone-repos-no-match = Ningún repositorio coincide. Escribe owner/name o una URL para clonarlo directamente.
clone-repos-failed = No se pudieron obtener tus repositorios
clone-repos-failed-hint = Escribe owner/name o una URL para clonarlo directamente.
clone-repo-typed = Clona exactamente lo que has escrito

## Its list of the folders to clone into

clone-place-typed = Carpeta que has escrito
clone-place-repos = { $count ->
    [one] Contiene { $count } repositorio que añadiste
   *[other] Contiene { $count } repositorios que añadiste
}
clone-place-holder = { $count ->
    [one] Contiene { $count } carpeta de confianza
   *[other] Contiene { $count } carpetas de confianza
}
clone-place-trusted = Claude Code confía en esta carpeta
clone-place-no-match = Ninguna carpeta coincide. Escribe una ruta que empiece por / para clonar en esa carpeta.
clone-place-server-offline = Sin conexión: ahora no puede clonar
clone-place-server-old = Ahora no puede clonar: gasho-daemon es anterior a 0.10.0

## Its folder's name

clone-name-at = Clonar en
clone-name-does = Clona { $repo } en { $server }
clone-name-taken = Esta carpeta ya existe. Usa otro nombre.
clone-name-server-offline = Ahora no se puede clonar en { $server } porque está sin conexión. Elige otra ubicación.
clone-name-server-old = Ahora no se puede clonar en { $server } porque su gasho-daemon es anterior a 0.10.0. Elige otra ubicación.

## The clone as it goes, and how it ended

clone-stage-register = Añadirlo a la barra lateral
clone-stage-wait = Los repositorios grandes pueden tardar hasta 10 minutos. No puedes cerrar esto hasta que termine.
clone-done-start = Crear una sesión aquí
clone-failed = No se pudo clonar
clone-failed-unknown = No se pudo clonar.
clone-failed-again = Elegir otro repositorio
clone-not-registered = Se clonó, pero no se pudo añadir
clone-not-registered-unknown = Se desconoce el motivo.
clone-not-registered-again = Intentar añadirlo de nuevo

## The clone whose end is not known: the connection was lost

clone-lost-cloning = Puede que no se haya clonado
clone-lost-cloning-hub = Se perdió la conexión con el servidor de Gasho durante la clonación. Puede que siga en marcha en el servidor de trabajo.
clone-lost-cloning-server = El servidor de trabajo perdió la conexión con el servidor de Gasho durante la clonación. Puede que allí siga en marcha.
clone-lost-cloning-hint = Esta carpeta aparecerá cuando termine la clonación. { $register }
clone-lost-cloning-server-hint = Esta carpeta aparecerá cuando termine la clonación. Espera a que el servidor de trabajo vuelva a conectarse. { $register }
clone-lost-registering = Se clonó, pero puede que no se haya añadido
clone-lost-registering-hub = Se perdió la conexión con el servidor de Gasho mientras se añadía.
clone-lost-registering-server = El servidor de trabajo perdió la conexión con el servidor de Gasho mientras se añadía.
clone-lost-registering-hint = ¿No está en la lista de la barra lateral? { $register }
clone-lost-registering-server-hint = ¿Sigue sin estar en la lista de la barra lateral cuando el servidor de trabajo vuelve a conectarse? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Carpeta creada: { $path }
clone-left-folder-not-made = No se pudo crear la carpeta: { $why }
clone-left-cloned = Repositorio clonado: { $path }
clone-left-not-cloned = No se pudo clonar: { $why }
clone-left-needs-trust = Claude Code pregunta si confías en la carpeta. Crea la sesión de nuevo para responder.

## The panel that adds a repository, beside the worktrees' title

clone-add = Añadir repositorio
clone-add-search = Busca o escribe una ruta que empiece por /
clone-add-from-github = Clonar desde GitHub…
clone-add-offered = Repositorios que puedes añadir
clone-add-typed = Carpeta que has escrito
clone-add-unreadable = Repositorios que no se pueden leer
clone-add-unregister = Quitar
clone-add-done = Añadido
clone-add-start = Crear sesión
clone-add-registered = Ya añadido
clone-add-failed = No se pudo añadir.
clone-add-refused = Al añadir { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = No hay servidores de trabajo.
clone-add-none-connected = No hay ningún servidor de trabajo conectado.
clone-add-server-offline = { $server } está sin conexión. Podrás añadir repositorios cuando se conecte.
clone-add-server-old = El gasho-daemon de { $server } es demasiado antiguo para añadir repositorios. Actualiza gasho-daemon.
clone-add-offers-old = El gasho-daemon de { $server } es demasiado antiguo para sugerir repositorios. Actualiza gasho-daemon para ver sugerencias.
clone-add-no-match =
    Ningún repositorio coincide.
    Escribe una ruta que empiece por / para añadir una carpeta que no está en la lista.
clone-add-none-trusted =
    No hay repositorios Git en las carpetas en las que confía Claude Code.
    Escribe una ruta que empiece por / para añadir otra carpeta.
clone-add-all-registered =
    Ya añadiste todos los repositorios encontrados.
    Escribe una ruta que empiece por / para añadir otra carpeta.

## The sidebar's list while it is empty

clone-add-none-yet = Aún no hay repositorios.
clone-add-none-shown = No hay repositorios que mostrar.
