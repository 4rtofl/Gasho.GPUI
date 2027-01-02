<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：スペイン語

[用語集](../glossary.md)の語の、スペイン語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者は tú で呼び、命令形も tú にする（Escribe, Elige）。スペインと中南米のどちらでも通じる語を選ぶ（equipo, dispositivo, archivo, añadir。ordenador・computadora・vosotros は使わない）
- ボタン・メニューは不定形（Copiar, Enviar）。進行中は現在分詞に … を付ける（Enviando…）。大文字は文の始めと固有名詞だけ
- 引用符は “ ”。疑問文は ¿ で始める。句点は英語にあるものだけに付ける
- 数の形は `[one]`（1）と `*[other]`。前に付く動詞や、後ろの形容詞も数に合わせる（1 sesión espera／2 sesiones esperan）
- 「〜できませんでした」は No se pudo …（複数のものは No se pudieron …）、「〜できません」は No se puede …。起きたことは、ふつう点過去で書く（Se perdió la conexión）
- **sesión は 2 つの意味になる。** エージェントのセッションは crear（始める）・abrir（開く）・finalizar（終わらせる）を使い、iniciar sesión・cerrar sesión はアカウントのログイン・ログアウトだけに使う。ログインのページは página de acceso
- 「〜を待っている」に動詞が続くときは esperar a que …（Espera a que apruebes el plan）。espera que … は「〜を望む」とも読めるので使わない
- 時刻や名前の差し込みの前には、性や数で変わる冠詞を置かない（「a las { $time }」は 1:05 で合わなくなるので、コロン・かっこ・コンマで続ける。09:00 のように 2 桁で来る所だけは a las を使う）
- 状態の名前は、指すものの性と数に合わせる（sesión・pestaña・rama・skill は女性、worktree・turno・plugin・prompt・PR・issue は男性）
- パーセントは、アプリがほかの所で書く形に合わせて、空白なし（0,1%）

## 用語

| 英語 | スペイン語 | 注 |
| --- | --- | --- |
| working server | servidor de trabajo | 縮めて servidor だけにしない（Gasho サーバーと区別が付かない）。入らない所は、名前を出さない言い方にする（Se ejecuta en） |
| Gasho server | servidor de Gasho | |
| device | dispositivo | working server などの機械は equipo |
| this device | este dispositivo | |
| terminal | terminal | 女性（la terminal） |
| register this device | registrar este dispositivo | 名詞は registro。リポジトリには使わない（añadir） |
| registration code | código de registro | |
| unregister | anular el registro | ボタンは Anular registro |
| update | actualizar | 名詞は actualización |
| revert | revertir | Revertir a { $version } |
| offline | sin conexión | つながっているときは conectado |
| repository | repositorio | |
| add a repository | añadir un repositorio | |
| remove | quitar | 一覧から除く。プラグインを外すときも同じ |
| delete | eliminar | 消える。quitar と使い分ける |
| worktree | worktree | 男性。複数は worktrees |
| branch | rama | |
| folder | carpeta | |
| viewer | visor | |
| trust | confiar en | trusted folder は carpeta de confianza |
| heading | encabezado | |
| your own statuses | tus propios estados | 選択肢の名前としては Tus propios estados |
| location | ubicación | |
| session | sesión | ログインの sesión と紛れない動詞を使う（決まりを見る） |
| start | crear | セッションについて。Iniciar は、sesión が続かないボタンと、エージェントやチャットに使う |
| reopen | reabrir | |
| pause | pausar | 状態は en pausa |
| resume | reanudar | Resuming は Reanudando |
| fork | bifurcar | 名詞は bifurcación |
| conversation | conversación | |
| past conversations | conversaciones anteriores | |
| chat | chat | |
| prompt | prompt | 男性。複数は prompts |
| message | mensaje | |
| reply | respuesta | エージェントの答え。使う人の答えも respuesta なので、tu respuesta と書いて分ける |
| turn | turno | |
| message box | campo de mensaje | |
| attachment | adjunto | |
| attach | adjuntar | |
| schedule | programar | |
| agent | agente | |
| subagent | subagente | |
| tool | herramienta | |
| tool call | llamada a herramienta | 複数は llamadas a herramientas |
| skill | skill | 女性。Claude Code のスペイン語の資料と同じ |
| message along the way | mensaje intermedio | |
| steps | pasos | |
| running in the background | en segundo plano | |
| the official app | la app oficial | aplicación でなく app で揃える |
| waiting for you | espera tu respuesta | 複数は esperan。狭い所と見出しでは Te espera／Te esperan |
| ready for input | listo para seguir | sesión なら lista。名前だけのときは、lista が「一覧」に読めるので Listo para seguir |
| working | trabajando | |
| done | completado | |
| unknown | desconocido | |
| permission request | solicitud de permiso | |
| allow | permitir | always allow は permitir siempre |
| deny | denegar | |
| question | pregunta | |
| plan | plan | |
| approve | aprobar | |
| view | ver | |
| control | controlar | 名詞は control |
| interrupted | interrumpido | 動詞は interrumpir |
| account | cuenta | |
| log in | iniciar sesión | Not logged in は No has iniciado sesión |
| log out | cerrar sesión | 「cerrar sesión en { $name }」と続ける |
| login | inicio de sesión | |
| logout | cierre de sesión | |
| usage | uso | |
| limit | límite | |
| weekly limit | límite semanal | |
| model | modelo | |
| API connection | conexión de API | API key は clave de API |
| Home | Inicio | |
| Settings | Ajustes | 1 つの設定は ajuste。設定ファイルは archivo de configuración |
| Devices | Dispositivos | |
| Plugins | Plugins | |
| sidebar | barra lateral | |
| footer | pie | |
| tab | pestaña | |
| notification | notificación | |
| log | log | |
| plugin | plugin | 男性 |
| automation | automatización | |
| draft | borrador | |
| paused | en pausa | |
| install | instalar | |
| enable | activar | turn on も同じ。Reactions の有効は、数で変わらない En activo |
| disable | desactivar | turn off も同じ |
| More tools | Más herramientas | |
| default | por defecto | 性と数で変わらないので、predeterminado でなくこちらで揃える |
| Reset to default | Restablecer | |
| filter | filtrar | |
| sort | ordenar | |
| reorder | reordenar | |
| pin | anclar | |
| unpin | desanclar | |
| Cancel | Cancelar | やめる（Never mind）は Ahora no |
| Undo | Deshacer | |
| Copy | Copiar | |
| Send | Enviar | |
| orchestration | orquestación | 設定と、開始画面の切り替えの名前としては Orquestación |
| orchestrator | orquestador | 男性。セッションやモデルを指すときも、形を変えずに名詞で使う |
| role | rol | 男性。複数は roles |
| candidate | candidato | |
| hand over | traspasar | 名詞は traspaso。ただ別のモデルに替えるだけのときは cambiar |
| built-in | integrado | built-in defaults は valores por defecto integrados。狭い所とボタンでは valores integrados |
