# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = Orquestación

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = Esta sesión se convierte en el orquestador: asigna trabajo a sesiones de otros agentes y modelos, y reúne los resultados.
orchestration-commander-model = Modelo del orquestador
orchestration-launch = Iniciar con orquestación…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $limit } de { $agent }
orchestration-limit-of-account = { $limit } de { $agent } ({ $account })
orchestration-limit-of-model = Límite de uso ({ $model })
orchestration-reached = { $limit } alcanzado.
orchestration-used = { $limit }: { $percent }% usado.
orchestration-near = { $limit } casi alcanzado.
orchestration-as-reached = { $limit } alcanzado
orchestration-as-used = { $limit }: { $percent }% usado
orchestration-as-near = { $limit } casi alcanzado
orchestration-resets = { " " }{ $reset }.
orchestration-reset-done = { " " }Ya se restableció.
orchestration-stays-once-usable = Podrás continuar en esta conversación cuando el modelo vuelva a estar disponible
orchestration-stays-after-reset = Podrás continuar en esta conversación cuando se restablezca el límite
orchestration-stays = Puedes continuar en esta misma conversación
orchestration-not-switched = “No cambiar”: { $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = Traspaso del orquestador
orchestration-handoff-about = “Traspasar” convierte el modelo que elijas en el nuevo orquestador. Este recibe el progreso de los pasos y el trabajo en curso, y continúa. Esta conversación se conserva.
orchestration-handoff-none = Ahora ningún modelo puede tomar el relevo: no están disponibles o les queda poco uso. Esta conversación se conserva.
orchestration-handoff-best = Recomendado
orchestration-handoff-keep = No cambiar
orchestration-handoff-go = Traspasar
orchestration-handoff-going = Traspasando…
orchestration-handoff-failed = Algo salió mal. Inténtalo de nuevo.
orchestration-handoff-notice = Traspaso de “{ $session }”: { $says }
orchestration-rerouted = Se cambió de { $from } a { $to }
orchestration-trust = Confianza en la carpeta
orchestration-trust-asks = ¿Confiar en esta carpeta e iniciar “{ $name }”?
orchestration-trust-about = Si confías en ella, Claude Code podrá leer y escribir los archivos de esta carpeta y ejecutar comandos. La configuración y los hooks de la carpeta pueden ejecutarse sin preguntarte. Claude Code recordará tu decisión y no se te volverá a preguntar.
orchestration-trust-changed = Las advertencias de Claude Code han cambiado, así que todavía no se confía en la carpeta. Revisa las nuevas advertencias y vuelve a responder.
orchestration-trust-refusing = “No confiar”: la tarea no se inicia y se avisa al orquestador
orchestration-trust-refuse = No confiar
orchestration-trust-go = Confiar e iniciar
orchestration-trust-going = Iniciando…
orchestration-trust-notice = Confianza en la carpeta de “{ $name }”: { $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = { $agent } no está instalado
orchestration-logged-out = No has iniciado sesión en { $agent }
orchestration-untold = No se pudo comprobar el estado de { $agent }
orchestration-no-account = Esta conexión de API no existe

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count ->
    [one] { $count } rol · { $changed }
   *[other] { $count } roles · { $changed }
}
orchestration-value-built-in = valores integrados
orchestration-value-changed = con cambios
orchestration-needs-update = Requiere una actualización
orchestration-old-hub = Hace falta un servidor de Gasho (gasho-hub) que pueda guardar estos ajustes. Actualiza gasho-hub para cambiarlos aquí.
orchestration-old-daemon = Ningún servidor de trabajo tiene un gasho-daemon compatible con estos ajustes. Actualiza gasho-daemon para cambiarlos aquí.
orchestration-not-saved-yet = Lo que se muestra aquí aún no se ha guardado. Tus otros dispositivos y gasho-daemon siguen usando los ajustes anteriores.
orchestration-not-kept = No se pudo guardar: { $why }
orchestration-discard = Descartar cambios
orchestration-save-again = Guardar de nuevo
orchestration-reset = Restablecer
orchestration-reset-ask = ¿Borrar todos los ajustes de orquestación y volver a los valores por defecto integrados? También se borrarán los roles que añadiste y los puntos fuertes que editaste.
orchestration-reset-confirm = Volver a los valores integrados

## Its orchestrator

orchestration-commander = Orquestador
orchestration-commander-about = El modelo que aparece elegido cuando activas “Orquestación” al crear una sesión
orchestration-commander-none = Sin definir (se elige al crear la sesión)
orchestration-own-model = Modelo por defecto
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model } (conexión de API)
orchestration-api-of = Conexión de API para { $agent }

## Its roles

orchestration-roles = Modelos para cada rol
orchestration-roles-about = Los roles del trabajo que asigna el orquestador. Asume cada rol el primer candidato que se pueda usar, de arriba abajo. Igual en todos los dispositivos.
orchestration-role = Rol
orchestration-role-model = Modelo
orchestration-role-and-model = Rol y modelo
orchestration-role-own = Personalizado
orchestration-role-changed = Modificado
orchestration-role-no-model = Ahora no hay ningún modelo disponible
orchestration-role-others = y { $count } más
orchestration-passed = { $model }: { $why }
orchestration-unread = gasho-daemon lee la lista de modelos de { $agent } cuando le asigna trabajo por primera vez
orchestration-unread-short = Aún no se sabe si se puede usar
orchestration-role-reset = Restablecer este rol
orchestration-role-delete = Eliminar este rol
orchestration-candidate-add = Añadir un modelo…
orchestration-candidate-remove = Quitar de los candidatos
orchestration-role-new = Añadir un rol
orchestration-role-new-name = Nombre del rol (ejemplo: Traducción)
orchestration-role-new-model = Modelo…
orchestration-role-new-add = Añadir
orchestration-role-no-name = Escribe un nombre para el rol.
orchestration-role-there = “{ $name }” ya existe.
orchestration-role-pick-model = Elige un modelo para el rol.
orchestration-role-too-many = Puedes cambiar o añadir hasta { $max } roles en total.

## The Effort of a role

orchestration-effort-recommended = Recomendado
orchestration-effort-recommended-of = Recomendado ({ $levels })
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = Fijo
orchestration-effort-as-role = Igual que el rol
orchestration-effort-fixed-about = Se ejecuta en este nivel, decida lo que decida el orquestador, o en uno cercano si el modelo no lo tiene.
orchestration-effort-about = El orquestador lo decide según la dificultad del trabajo.
orchestration-effort-usual-about = Normalmente, { $usual }. El orquestador puede cambiarlo según el trabajo.
orchestration-effort-range-about = Normalmente, { $usual }; para trabajos difíciles, { $hard }. El orquestador puede cambiarlo.

## What the models are good at

orchestration-models = Puntos fuertes de los modelos
orchestration-models-about = El orquestador los consulta al elegir un modelo para el trabajo. Igual en todos los dispositivos.
orchestration-models-others = Otros modelos ({ $count })
orchestration-models-none = Aún no hay nada escrito
orchestration-tags = Puntos fuertes (separados por comas)
orchestration-tags-example = Ejemplo: rápido, investigación
orchestration-tags-too-many = Puedes escribir hasta { $max } puntos fuertes.
orchestration-tag-too-long = Cada punto fuerte puede tener hasta { $max } caracteres.
orchestration-note = Notas
orchestration-note-example = Ejemplo: se le da bien revisar Rust
orchestration-model-reset = Restablecer
orchestration-model-clear = Borrar

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = Cuando queda poco uso
orchestration-limits-about = Qué parte de un límite se puede usar antes de que el trabajo pase a otro modelo, para que no se detenga. El trabajo asignado cambia de modelo automáticamente; en el caso del orquestador, se te pregunta antes. Igual en todos los dispositivos.
orchestration-limits-worker = Trabajo asignado
orchestration-limits-worker-about = Al llegar a este porcentaje, el trabajo pasa automáticamente al siguiente candidato del rol
orchestration-limits-commander-about = Al llegar a este porcentaje, se te pregunta en la conversación si quieres traspasar el trabajo a otro modelo
orchestration-limits-default = { $share }% (por defecto)
