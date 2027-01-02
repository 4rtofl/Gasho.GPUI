# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Começar
setup-method = Método de configuração
setup-method-note = Você pode fazer a configuração de servidores a qualquer momento.
setup-quick = Configuração rápida
setup-quick-note-mac = Configura o Gasho neste Mac.
setup-quick-note-pc = Configura o Gasho neste PC.
setup-servers = Configuração de servidores
setup-servers-note = Conecta aos seus servidores por SSH e configura o Gasho neles.
setup-have-server = Já tem um servidor Gasho?
setup-daemon-stopped = O Daemon não está em execução
setup-daemon-not-ready = Não foi possível preparar o Daemon.
setup-back = Voltar à configuração

## The machines

setup-step-machines = Máquinas
setup-step-software = Outros programas
setup-machines-title = Máquinas para executar agentes
setup-machines-note = Adicione por SSH as máquinas em que seus agentes vão trabalhar.
setup-machines-none = Nenhuma máquina à qual você já se conectou foi encontrada.
setup-machine-add = Adicionar uma máquina
setup-os-unknown = SO desconhecido
setup-connecting = Conectando
setup-ssh-unreachable = Não é possível conectar a { $host }. Verifique o endereço e se o servidor SSH está em execução.
setup-next = Próximo

## Adding a machine

setup-add-title = Adicionar uma máquina
setup-add-name = Nome de exibição
setup-add-host = Nome do host
setup-add-more = Configurações avançadas
setup-add-port = Porta (opcional)
setup-add = Adicionar
setup-add-required = Digite um nome de exibição e um nome do host.
setup-port-invalid = Digite um número de porta de 1 a 65535.
setup-add-already = { $host } já está na lista.

## Editing how a machine is connected to

setup-edit = Editar conexão
setup-edit-user = Nome de usuário
setup-edit-address = Endereço da máquina
setup-edit-port = Porta
setup-edit-rejoins = Ao salvar, a conexão é refeita com os novos dados.
setup-edit-required = Digite um nome de usuário e o endereço da máquina.
setup-edit-listed = { $host } já está na lista.

## Connecting to a machine

setup-connect-title = Conectar à máquina
setup-ssh-going = Conectando por SSH…
setup-trust = É a primeira vez que você se conecta a esta máquina. Verifique a impressão digital dela. Continuar a conexão?
setup-trust-yes = Sim
setup-trust-no = Não
setup-checking = Verificando
setup-print-write = Digitar a impressão digital
setup-print-label = Impressão digital obtida na máquina
setup-print-match = Comparar e conectar
setup-print-required = Digite a impressão digital.
setup-print-differs = As impressões digitais não coincidem.
setup-password = Senha
setup-connect = Conectar
setup-password-required = Digite a senha.
setup-password-wrong = A senha está incorreta. Digite-a de novo.
setup-refused = Não foi possível conectar com uma chave SSH, e a máquina não permite senhas.
setup-refused-mac = Registre a chave pública deste Mac na máquina e conecte de novo.
setup-refused-pc = Registre a chave pública deste PC na máquina e conecte de novo.

## What is to be installed, before it is

setup-confirm-title = Confirmar a instalação
setup-confirm-daemon = Máquinas para instalar o Daemon
setup-confirm-daemon-note = O Daemon é um app que fica sempre em execução para que o Gasho possa controlar os agentes.
setup-confirm-windows = Não é possível instalar o Daemon por SSH em máquinas Windows.
setup-relay = Servidor de retransmissão
setup-relay-note = O Gasho precisa de um servidor de retransmissão que reúna os Daemons.
setup-relay-windows = Em uma máquina Windows, você mesmo instala o servidor de retransmissão. Abra este arquivo na máquina escolhida. Para que outras máquinas se conectem, permita nela a porta TCP 7742 no Firewall do Windows.
setup-relay-windows-off = O servidor de retransmissão não está em execução em { $machine }. Abra o arquivo baixado nessa máquina e tente novamente.
setup-relay-best = Recomendada
setup-relay-find = Buscar máquinas
setup-relay-none = Nenhuma máquina encontrada.
setup-install = Instalar
setup-terminal-run = Execute este comando em um terminal em { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Instalar outros programas
setup-software-none = Você precisa de pelo menos um destes agentes: Claude Code, Codex, Antigravity ou Qwen Code.
setup-install-all = Instalar em todas
setup-login = Fazer login
setup-git-set = Configurar
setup-choose-machine = Escolher uma máquina para o { $product }
setup-do-install = Instalar em { $machine }
setup-do-login = Fazer login em { $machine }
setup-do-git = Configurar em { $machine }
setup-waiting = Em espera
setup-installing = Instalando
setup-failed = Falhou
setup-logged-in = Login feito
setup-git-done = Configurado
setup-optional = Opcional
setup-left = { $count ->
    [one] { $count } máquina restante
   *[other] { $count } máquinas restantes
}
setup-installing-on = Instalando em { $machines }
setup-core-installing = Instalando o servidor de retransmissão e o Daemon
setup-not-installed = Não foi possível instalar em { $machine }: { $product }
setup-relay-unreachable = Não é possível conectar a { $host }. Verifique o endereço e se o servidor de retransmissão está em execução.
setup-relay-shut-out = O servidor de retransmissão em { $host } não aceita conexões do Tailscale. Adicione GASHO_ALLOW_NETS=lan,tailscale a ~/.config/gasho/hub.env nessa máquina e reinicie o gasho-hub.
setup-relay-another = { $server } não é o servidor de retransmissão escolhido. Verifique o endereço.
setup-daemon-left = Não foi possível remover o registro do Daemon em { $machine }. Pare o Daemon por lá em um terminal.
setup-open = Abrir o Gasho
setup-quick-title-mac = Gasho neste Mac
setup-quick-title-pc = Gasho neste PC
setup-quick-installing-mac = Instalando neste Mac…
setup-quick-installing-pc = Instalando neste PC…
setup-quick-agent = Instalar um agente
setup-quick-failed = { $count ->
    [one] Não foi possível instalar { $count } item
    [many] Não foi possível instalar { $count } de itens
   *[other] Não foi possível instalar { $count } itens
}

## The terms agreed to before a product is installed

setup-terms-title = Instalar o { $product }
setup-terms-note = Ao instalar, você concorda com estes termos.
setup-terms-on = Instalar em: { $machines }
setup-terms-use = Termos de uso
setup-terms-commercial = Termos comerciais
setup-terms-consumer = Termos para consumidores
setup-terms-open = Abrir “{ $terms }” ({ $maker })
setup-agree = Concordar e instalar

## Logging in, and Git

setup-login-title = Fazer login no { $product } em { $machine }
setup-quick-login = Fazer login no { $product }
setup-login-next = Em seguida, você fará login em { $machines }.
setup-git-title = Configurar o Git
setup-git-note = Este nome e este e-mail ficam registrados nos seus commits.
setup-git-on = Máquinas: { $machines }
setup-git-name = Nome
setup-git-email = E-mail
setup-git-required = Digite um nome e um e-mail.
setup-git-email-invalid = Verifique o formato do e-mail.

## The server the person has already

setup-hub-title = Conectar a um servidor de retransmissão
setup-hub-address = Endereço do servidor de retransmissão
setup-hub-required = Digite o endereço do servidor de retransmissão.
setup-hub-invalid = Verifique o formato do endereço.
