# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugins
plugins-search = Procurar por nome ou função
plugins-tab-installed = Instalados
plugins-tab-find = Explorar
plugins-tab-updates = Atualizações
plugins-none-match = Nenhum plugin correspondente.
plugins-none-to-update = Não há plugins para atualizar.
plugins-none-installed = Ainda não há plugins instalados.
plugins-no-catalog = Não há catálogo do GashoPlugins.
plugins-catalog-loading = A carregar o catálogo…
plugins-catalog-empty = O GashoPlugins não tem plugins.
plugins-catalog-not-loaded = O catálogo ainda não foi carregado.
plugins-on-server = Os plugins instalados no servidor Gasho.
plugins-catalog-failed = Não foi possível carregar o catálogo: { $why }

## Updating them all

plugins-update-all = Atualizar tudo ({ $count })
plugins-updating-all = A atualizar ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Atualizar { $count } plugin?
   *[other] Atualizar { $count } plugins?
}
plugins-update-all-how = As novas versões são descarregadas do GashoPlugins e substituem as atuais, uma de cada vez. Cada uma começa logo a funcionar, nos ecrãs abertos e no gasho-daemon.
plugins-update-all-failed-one = Um plugin que não possa ser atualizado fica como está e os restantes continuam.
plugins-update-all-leaving = Se sair deste ecrã, a atualização do plugin em curso termina, mas os seguintes não são atualizados.
plugins-confirm-update = Atualizar

## A card and its button

plugins-actions = { $count ->
    [one] { $count } ação
   *[other] { $count } ações
}
plugins-asks = O que o plugin pede ao Gasho para fazer
plugins-install = Instalar
plugins-installing = A instalar…
plugins-installed = Instalado
plugins-is-installed = Instalado
plugins-update = Atualizar
plugins-updating = A atualizar…
plugins-updated = Atualizado

## What a plugin may do, one to a line

plugins-may-input = Enviar mensagens para sessões
plugins-may-launch = Iniciar novas sessões
plugins-may-remove-session = Eliminar sessões
plugins-may-remove-worktree = Eliminar worktrees
plugins-may-notification = Receber as notificações das sessões
plugins-may-terminal = Abrir terminais
plugins-permissions = Permissões: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = Não corre em nenhum servidor de trabalho.
plugins-old-daemon = Há um gasho-daemon desatualizado.
plugins-not-in-catalog = Não está no catálogo do GashoPlugins.
plugins-absorbed = Já faz parte do Gasho. Remova o plugin.
plugins-two-themes = Há dois ou mais temas ativados, e o que está em uso é { $theme }. Desative os que não usa.
plugins-version-needs-api = { $version } requer a API { $api }.
plugins-needs-api = Este Gasho não o pode usar (requer a API de plugins { $api }).
plugins-disabled = Está desativado.
plugins-in-development = Em desenvolvimento (ligado a uma pasta)
plugins-web-part = A parte que acrescenta aos ecrãs não funciona na app Gasho para computador (use o browser).

## Its detail

plugins-asks-nothing = Não atua em sessões nem em worktrees
plugins-where = Onde corre
plugins-where-everywhere = Na app e em todos os servidores de trabalho
plugins-where-app = Só na app
plugins-open-settings = Abrir as definições deste plugin
plugins-enabled-at-once = É ativado assim que é instalado.
plugins-detail-installing = A instalar…
plugins-detail-updating = A atualizar…
plugins-detail-changing = A alterar…
plugins-update-to = Atualizar para v{ $version }
plugins-enable = Ativar
plugins-disable = Desativar
plugins-remove = Remover
plugins-remove-link = Remover (eliminar a ligação à pasta)
plugins-disabled-everywhere = Está desativado, por isso não corre em nenhum servidor de trabalho.
plugins-no-working-servers = Ainda não há servidores de trabalho registados.

## How its part on a working server stands

plugins-state-running = Em execução
plugins-state-stopped = A iniciar
plugins-state-off = Desativado
plugins-state-old = gasho-daemon desatualizado
plugins-state-failed = Falhou

## Before it is installed

plugins-install-ask = Instalar { $name }?
plugins-version-description = { $version } · { $description }
plugins-install-note = É ativado assim que é instalado. Os plugins funcionam com as mesmas permissões que os ecrãs do próprio Gasho.
plugins-install-servers = A parte que corre nos servidores de trabalho corre em todos eles, incluindo os que registar mais tarde.

## Removing it, with 元に戻す

plugins-removed = { $name } removido
plugins-restored = { $name } reposto

## Its settings

plugins-setting-shared = Partilhada por todos os dispositivos
plugins-not-a-number = Introduza um número.

## Errors

plugins-not-installed-now = Não foi possível instalar.
plugins-not-updated = Não foi possível atualizar.
plugins-not-updated-to = Não foi possível atualizar para { $version }.
plugins-not-removed = Não foi possível remover.
plugins-failed-why = { $failed } { $why }
plugins-waiting = Outra alteração ainda está em curso.
plugins-is-missing = O plugin não está instalado.
plugins-is-disabled = O plugin está desativado.
plugins-api-unsupported = Esta versão da API de plugins não é suportada.
plugins-result-unknown = A ligação ao servidor Gasho foi perdida, por isso o resultado é desconhecido.
