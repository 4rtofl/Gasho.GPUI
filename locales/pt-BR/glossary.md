<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：ポルトガル語（ブラジル）

[用語集](../glossary.md)の語の、ポルトガル語（ブラジル）での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は você で呼びます。文は短く、ふつうの話し言葉に近い書き言葉にします。
- ボタンとメニューは不定形（Copiar・Enviar・Excluir）、手順と入力欄の説明は命令形（Digite・Escolha）にします。
- 大文字は文の始めと固有の名前だけにします（Nova sessão）。画面の名前を文の中で指すときは大文字で始めます（tela Dispositivos・tela Início）。
- 引用符は “ ” です。三点リーダーは … です。
- 数の形は [one]（0 と 1）と *[other] の 2 つです。差し込みが数なら、英語に形が無くても、性・数の合う形に分けてよいです。
- できなかったこと・できないことは「Não foi possível ＋不定形」「Não é possível ＋不定形」にします。
- 性：sessão・conversa・worktree・conta・skill・issue・Reaction は女性、turno・prompt・branch・commit・PR・plugin・chat は男性です。
- エージェントとソフトウェアの名前には男性の冠詞を付けます（o Claude Code、o { $agent }、o gasho-daemon）。利用者が付けた名前（機械・セッション・リポジトリ）には冠詞を付けず、em { $server } のように書きます。
- 時刻の前は às、日付は「6 de dez. de 2026」の順です。経過は há { … } で、time.ftl の「há 5 minutos」はそのまま文に入ります（Verificado há 5 minutos）。
- 「Para」は「〜のために」とも読めるので、文の始めで「止める」の意味には使わず、Interrompe と書きます。

## 用語

| 英語 | ポルトガル語（ブラジル） | 注 |
| --- | --- | --- |
| working server | servidor de trabalho | 複数は servidores de trabalho。欄が狭いところ（reactions-working-server）は、Roda em（動く場所）と書く |
| Gasho server | servidor Gasho | |
| device | dispositivo | |
| this device | este dispositivo | |
| terminal | terminal | 文字の画面だけ。機械は dispositivo |
| register this device | registrar este dispositivo | リポジトリの登録は adicionar |
| registration code | código de registro | |
| unregister | remover registro | Cancelar のボタンと並ぶので、cancelar registro にしない |
| update | atualizar | 名詞は atualização |
| revert | reverter | |
| offline | offline | |
| repository | repositório | |
| add a repository | adicionar um repositório | 絞り込みのメニュー（sidebar-filter-manage）は幅が狭いので「Adicionar/remover repositórios…」。app-register-folder-in-menu も同じ形で引く |
| remove | remover | 一覧から除くだけのとき |
| delete | excluir | 消えるとき |
| worktree | worktree | 女性。複数は worktrees |
| branch | branch | 男性。複数は branches |
| folder | pasta | |
| viewer | visualizador | |
| trust | confiar em | |
| heading | grupo | worktree を分けて並べる名前。seção は sessão と見分けにくいので使わない |
| your own statuses | Status personalizados | |
| location | Local | |
| session | sessão | |
| start | iniciar | |
| reopen | reabrir | |
| pause | pausar | |
| resume | retomar | |
| Resuming | Retomando | |
| fork | fork | 男性。動詞は criar um fork |
| conversation | conversa | |
| past conversations | conversas anteriores | |
| chat | chat | Just Chat の会話だけ |
| prompt | prompt | |
| message | mensagem | |
| reply | resposta | |
| turn | turno | |
| message box | caixa de mensagem | |
| attachment | anexo | |
| attach | anexar | |
| schedule | agendar | |
| agent | agente | |
| subagent | subagente | |
| tool | ferramenta | |
| tool call | chamada de ferramenta | |
| skill | skill | 女性。複数は skills |
| message along the way | mensagem intermediária | |
| steps | etapas | |
| running in the background | em execução em segundo plano | |
| the official app | o app oficial | |
| waiting for you | Aguardando você | |
| Waiting | Aguardando | |
| ready for input | pronta para o próximo prompt | Aguardando は使わない（確認待ちと分ける） |
| working | Trabalhando | |
| idle | Ociosa | 数や見出しでは Ociosas |
| done | Concluído | 主語が女性なら Concluída（セッションの状態と通知の種類は sessão に合わせて Concluída、turno は Concluído） |
| unknown | Desconhecido | |
| permission request | solicitação de permissão | |
| allow | permitir | |
| deny | negar | |
| question | pergunta | |
| plan | plano | |
| approve | aprovar | |
| view | ver | |
| control | controlar | |
| interrupted | Interrompido | 動詞は interromper。止めるボタンは Parar |
| account | conta | |
| log in | fazer login | ボタンは Fazer login |
| log out | sair | Sair da conta { $name } の形にする |
| login | login | していない状態は Sem login |
| logout | saída da conta | |
| usage | uso | |
| limit | limite | |
| weekly limit | limite semanal | |
| model | modelo | |
| API connection | conexão de API | |
| Home | Início | 文の中では na tela Início |
| Settings | Configurações | |
| Devices | Dispositivos | |
| Plugins | Plugins | |
| sidebar | barra lateral | |
| footer | rodapé | |
| tab | aba | |
| notification | notificação | |
| log | log | |
| plugin | plugin | |
| automation | automação | |
| draft | rascunho | |
| paused | em pausa | Reactions と自動処理。見出しにも札にも使うので、性・数の無い形にする（有効は Em operação） |
| install | instalar | |
| remove（プラグイン） | remover | |
| enable | ativar | |
| disable | desativar | |
| More tools | Mais ferramentas | |
| default | padrão | |
| Reset to default | Restaurar padrão | |
| filter | filtrar | |
| sort | ordenar | |
| reorder | reordenar | |
| pin | fixar | |
| unpin | desafixar | |
| Cancel | Cancelar | |
| Undo | Desfazer | |
| Copy | Copiar | |
| Send | Enviar | |
| Never mind（やめる） | Agora não | Cancelar と書かないところ |
| orchestration | orquestração | 設定と、開始画面の切り替えの名前としては Orquestração |
| orchestrator | orquestrador | 男性。セッションやモデルを指すときも、形を変えずに名詞で使う |
| role | papel | 男性。複数は papéis。função は「機能」とも読めるので使わない |
| candidate | candidato | |
| hand over | transferir | 名詞は transferência。ただ別のモデルに替えるだけのときは trocar |
| built-in | integrado | built-in defaults は padrões integrados |
