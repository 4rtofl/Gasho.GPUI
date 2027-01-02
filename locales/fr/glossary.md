<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# 用語集：フランス語

[用語集](../glossary.md)の語の、フランス語での訳です。語の意味は、そちらにあります。

## 決まり

- 利用者には vous で話す。ボタン・メニュー・ツールチップは動詞の不定形（Copier・Supprimer）、押すと何が起きるかの説明は三人称の現在形（Démarre une session…）にする
- 文の始めだけを大文字にする。ボタンと見出しに終わりの句点は付けず、説明とエラーの文には付ける
- 引用符は « »。« の後ろ、» の前、: ; ? ! の前は U+00A0。数と単位の間（5 Mo・3 h・0,1 %）も U+00A0。アポストロフィーは ’、三点リーダーは …
- 数の形は [one]（0 と 1）と *[other] の 2 つ。[many] は書かない
- 「〜できませんでした」は « Échec de … » か « Impossible de … » にする。進行中は名詞と … にする（Enregistrement…・Suppression…）
- 差し込みの名前の前に de を置かない（母音で始まると d’ になるため）。« la session { $name } » « sur { $name } » « pour { $name } » のように、名詞か、形の変わらない前置詞を置く
- 差し込みの名前に合わせて過去分詞の性が変わる言い方を避け、« { $name } : arrêt sur erreur » のように名詞で書く
- 性：session・conversation・discussion・branche・Reaction・PR・issue は女性、worktree・dépôt・dossier・prompt・skill・tour・plugin・fork・commit は男性
- したことの記録（最近の操作）は、名詞と過去分詞か、名詞だけで書く（Terminal ouvert・Suppression）
- キーの名前（Enter・Shift・Esc）、Effort・Fast・Ultracode・Stop は訳さない
- 共通の common-none は、女性の語（session・section・notification）に付くので Aucune、common-all は、どの語にも付くように Tout にする

## 用語

| 英語 | フランス語 | 注 |
| --- | --- | --- |
| working server | serveur d’exécution | エージェントを動かす機械。serveur だけにしない。幅の狭い欄の名前（reactions-working-server）は S’exécute sur |
| Gasho server | serveur Gasho | 文の始めと見出しでは Serveur Gasho |
| device | appareil | |
| this device | cet appareil | |
| terminal | terminal | |
| register this device | associer cet appareil | enregistrer（保存）と区別する。device と working server に使う。API connection を登録するのは ajouter、両方の画面で使うボタン common-register は Valider |
| registration code | code d’association | |
| unregister | dissocier | |
| update | mettre à jour、名詞は mise à jour | |
| revert | rétablir | 前の版に戻す |
| offline | hors ligne | |
| repository | dépôt | |
| add a repository | ajouter un dépôt | |
| remove | retirer | 一覧から除く。plugin は désinstaller |
| delete | supprimer | |
| worktree | worktree | 男性。複数は worktrees |
| branch | branche | |
| folder | dossier | |
| viewer | visionneuse | |
| trust | faire confiance à | 信頼しているフォルダーは dossier de confiance |
| heading | section | worktree を分ける見出し。文章の見出しは titre |
| your own statuses | vos propres statuts | 分け方の名前は « Vos propres statuts » |
| location | emplacement | |
| session | session | 女性 |
| start | démarrer | Reaction を動かすのは exécuter |
| reopen | rouvrir | |
| pause | mettre en pause | 状態は en pause |
| resume | reprendre | 名詞は reprise |
| fork | fork | 男性。動詞は créer un fork |
| conversation | conversation | |
| past conversations | conversations passées | |
| chat | discussion | Just Chat の会話。conversation と分ける |
| prompt | prompt | 男性 |
| message | message | |
| reply | réponse | エージェントの答え。利用者の答えは votre réponse |
| turn | tour | |
| message box | zone de saisie | |
| attachment | pièce jointe | |
| attach | joindre | |
| schedule | programmer | |
| agent | agent | |
| subagent | sous-agent | |
| tool | outil | |
| tool call | appel d’outil | |
| skill | skill | 男性。複数は skills |
| message along the way | message intermédiaire | |
| steps | étapes | |
| running in the background | en cours en arrière-plan | |
| the official app | l’application officielle | 幅の狭い入力欄では l’app officielle |
| waiting for you | réponse attendue | 狭い所と数の後では en attente |
| ready for input | prêt pour un prompt | en attente を使わない |
| working | en cours | 文の中では Claude travaille のように言う |
| done | terminé | |
| unknown | inconnu | |
| permission request | demande d’autorisation | |
| allow | autoriser | |
| deny | refuser | |
| question | question | |
| plan | plan | |
| approve | approuver | |
| view | voir | Senju の画面 |
| control | contrôler | Senju の画面 |
| interrupted | interrompu | |
| account | compte | |
| log in | se connecter | 名詞は connexion |
| log out | déconnecter | ボタンとメニューは Déconnecter、確かめの文は « Déconnecter { $name } ? »。Gasho から切断する意味に読まれないよう、se を付けない。名詞は déconnexion |
| usage | utilisation | |
| limit | limite | weekly limit は limite hebdomadaire、フッターでは hebdo |
| model | modèle | |
| API connection | connexion API | |
| Home | Accueil | |
| Settings | Paramètres | |
| Devices | Appareils | |
| Plugins | Plugins | |
| sidebar | barre latérale | |
| footer | pied de page | |
| tab | onglet | |
| notification | notification | |
| log | journal | |
| plugin | plugin | 男性 |
| automation | automatisation | |
| draft | brouillon | |
| paused | en pause | |
| install | installer | |
| enable | activer | |
| disable | désactiver | |
| More tools | Plus d’outils | |
| default | par défaut | アカウントの行のボタンは Définir par défaut。メニューは Utiliser par défaut pour …、したあとの知らせは « … est maintenant le compte par défaut » |
| Reset to default | Réinitialiser | |
| filter | filtrer | |
| sort | trier | |
| reorder | réorganiser | |
| pin | épingler | |
| unpin | désépingler | |
| Cancel | Annuler | |
| Undo | Annuler | フランス語では Cancel と同じ語になる。操作のあとの知らせにだけ出る |
| Copy | Copier | |
| Send | Envoyer | |
| orchestration | orchestration | 女性 |
| orchestrator | orchestrateur | 男性 |
| role | rôle | 男性 |
| candidate | candidat | 役割を受け持つモデルの候補 |
| hand over | passer le relais | 名詞は passage de relais、受け取る側は prendre le relais |
| built-in | intégré | valeurs par défaut intégrées のように名詞に合わせる。設定の一覧の「組込のまま」は sans modification、「変更あり」は avec modifications |
