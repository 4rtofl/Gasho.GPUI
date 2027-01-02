# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Começar
setup-method = Método de configuração
setup-method-note = Pode fazer a configuração de servidores a qualquer momento.
setup-quick = Configuração rápida
setup-quick-note-mac = Configura o Gasho neste Mac.
setup-quick-note-pc = Configura o Gasho neste PC.
setup-servers = Configuração de servidores
setup-servers-note = Liga aos seus servidores por SSH e configura o Gasho neles.
setup-have-server = Já tem um servidor Gasho?
setup-daemon-stopped = O Daemon não está em execução
setup-daemon-not-ready = Não foi possível preparar o Daemon.
setup-back = Voltar à configuração

## The machines

setup-step-machines = Máquinas
setup-step-software = Outro software
setup-machines-title = Máquinas para executar agentes
setup-machines-note = Adicione por SSH as máquinas em que os seus agentes vão trabalhar.
setup-machines-none = Não foi encontrada nenhuma máquina à qual já se tenha ligado.
setup-machine-add = Adicionar uma máquina
setup-os-unknown = SO desconhecido
setup-connecting = A ligar
setup-ssh-unreachable = Não é possível ligar a { $host }. Verifique o endereço e se o servidor SSH está em execução.
setup-next = Seguinte

## Adding a machine

setup-add-title = Adicionar uma máquina
setup-add-name = Nome a apresentar
setup-add-host = Nome do anfitrião
setup-add-more = Definições avançadas
setup-add-port = Porta (opcional)
setup-add = Adicionar
setup-add-required = Introduza um nome a apresentar e um nome do anfitrião.
setup-port-invalid = Introduza um número de porta de 1 a 65535.
setup-add-already = { $host } já está na lista.

## Editing how a machine is connected to

setup-edit = Editar ligação
setup-edit-user = Nome de utilizador
setup-edit-address = Endereço da máquina
setup-edit-port = Porta
setup-edit-rejoins = Ao guardar, a ligação é refeita com os novos dados.
setup-edit-required = Introduza um nome de utilizador e o endereço da máquina.
setup-edit-listed = { $host } já está na lista.

## Connecting to a machine

setup-connect-title = Ligar à máquina
setup-ssh-going = A ligar por SSH…
setup-trust = É a primeira vez que se liga a esta máquina. Verifique a impressão digital da máquina. Continuar a ligação?
setup-trust-yes = Sim
setup-trust-no = Não
setup-checking = A verificar
setup-print-write = Introduzir a impressão digital
setup-print-label = Impressão digital obtida na máquina
setup-print-match = Comparar e ligar
setup-print-required = Introduza a impressão digital.
setup-print-differs = As impressões digitais não coincidem.
setup-password = Palavra-passe
setup-connect = Ligar
setup-password-required = Introduza a palavra-passe.
setup-password-wrong = A palavra-passe está incorreta. Introduza-a novamente.
setup-refused = Não foi possível ligar com uma chave SSH, e a máquina não permite palavras-passe.
setup-refused-mac = Registe a chave pública deste Mac na máquina e volte a ligar.
setup-refused-pc = Registe a chave pública deste PC na máquina e volte a ligar.

## What is to be installed, before it is

setup-confirm-title = Confirmar a instalação
setup-confirm-daemon = Máquinas onde instalar o Daemon
setup-confirm-daemon-note = O Daemon é uma app que fica sempre em execução para que o Gasho possa controlar os agentes.
setup-confirm-windows = Não é possível instalar o Daemon por SSH em máquinas Windows.
setup-relay = Servidor de retransmissão
setup-relay-note = O Gasho precisa de um servidor de retransmissão que reúna os Daemons.
setup-relay-windows = Numa máquina Windows, o servidor de retransmissão é instalado manualmente. Abra este ficheiro na máquina escolhida. Para que outras máquinas se liguem, permita nela a porta TCP 7742 na Firewall do Windows.
setup-relay-windows-off = O servidor de retransmissão não está em execução em { $machine }. Abra o ficheiro transferido nessa máquina e tente novamente.
setup-relay-best = Recomendada
setup-relay-find = Procurar máquinas
setup-relay-none = Nenhuma máquina encontrada.
setup-install = Instalar
setup-terminal-run = Execute este comando num terminal em { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Instalar outro software
setup-software-none = Precisa de pelo menos um destes agentes: Claude Code, Codex, Antigravity ou Qwen Code.
setup-install-all = Instalar em todas
setup-login = Fazer login
setup-git-set = Configurar
setup-choose-machine = Escolher uma máquina para o { $product }
setup-do-install = Instalar em { $machine }
setup-do-login = Fazer login em { $machine }
setup-do-git = Configurar em { $machine }
setup-waiting = Em espera
setup-installing = A instalar
setup-failed = Falhou
setup-logged-in = Login efetuado
setup-git-done = Configurado
setup-optional = Opcional
setup-left = { $count ->
    [one] { $count } máquina restante
   *[other] { $count } máquinas restantes
}
setup-installing-on = A instalar em { $machines }
setup-core-installing = A instalar o servidor de retransmissão e o Daemon
setup-not-installed = Não foi possível instalar em { $machine }: { $product }
setup-relay-unreachable = Não é possível ligar a { $host }. Verifique o endereço e se o servidor de retransmissão está em execução.
setup-relay-shut-out = O servidor de retransmissão em { $host } não aceita ligações do Tailscale. Adicione GASHO_ALLOW_NETS=lan,tailscale a ~/.config/gasho/hub.env nessa máquina e reinicie o gasho-hub.
setup-relay-another = { $server } não é o servidor de retransmissão escolhido. Verifique o endereço.
setup-daemon-left = Não foi possível anular o registo do Daemon em { $machine }. Pare aí o Daemon num terminal.
setup-open = Abrir o Gasho
setup-quick-title-mac = Gasho neste Mac
setup-quick-title-pc = Gasho neste PC
setup-quick-installing-mac = A instalar neste Mac…
setup-quick-installing-pc = A instalar neste PC…
setup-quick-agent = Instalar um agente
setup-quick-failed = { $count ->
    [one] Não foi possível instalar { $count } item
    [many] Não foi possível instalar { $count } de itens
   *[other] Não foi possível instalar { $count } itens
}

## The terms agreed to before a product is installed

setup-terms-title = Instalar o { $product }
setup-terms-note = Ao instalar, aceita estes termos.
setup-terms-on = Instalar em: { $machines }
setup-terms-use = Termos de utilização
setup-terms-commercial = Termos comerciais
setup-terms-consumer = Termos para consumidores
setup-terms-open = Abrir “{ $terms }” ({ $maker })
setup-agree = Aceitar e instalar

## Logging in, and Git

setup-login-title = Fazer login no { $product } em { $machine }
setup-quick-login = Fazer login no { $product }
setup-login-next = A seguir, fará login em { $machines }.
setup-git-title = Configurar o Git
setup-git-note = Este nome e este endereço de e-mail ficam registados nos seus commits.
setup-git-on = Máquinas: { $machines }
setup-git-name = Nome
setup-git-email = Endereço de e-mail
setup-git-required = Introduza um nome e um endereço de e-mail.
setup-git-email-invalid = Verifique o formato do endereço de e-mail.

## The server the person has already

setup-hub-title = Ligar a um servidor de retransmissão
setup-hub-address = Endereço do servidor de retransmissão
setup-hub-required = Introduza o endereço do servidor de retransmissão.
setup-hub-invalid = Verifique o formato do endereço.
