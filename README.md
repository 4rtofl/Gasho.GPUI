<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

<p align="center">
  <a href="https://gasho.app">
    <img src="./assets/readme/logo.svg" width="76" height="76" alt="Gasho ロゴ" />
  </a>
</p>

<h1 align="center">Gasho</h1>

<p align="center">
  <strong>自分で作り変えられる、次世代の ADE（Agentic Development Environment）</strong>
</p>

<p align="center">
  <a href="https://github.com/4rtofl/Gasho.GPUI/releases"><img src="https://img.shields.io/github/v/release/4rtofl/Gasho.GPUI?label=canary&color=08C" alt="最新リリース" /></a>
  <img src="https://img.shields.io/badge/license-MPL--2.0-08C" alt="License: MPL-2.0" />
  <img src="https://img.shields.io/badge/macOS%20%7C%20Windows%20%7C%20Linux-4493F8" alt="対応 OS: macOS, Windows, Linux" />
  <a href="https://github.com/4rtofl/Gasho.GPUI"><img src="https://img.shields.io/github/stars/4rtofl/Gasho.GPUI?style=flat&label=%E2%98%85&color=08C" alt="GitHub stars" /></a>
</p>

<p align="center">
  <sub><strong>日本語</strong> · <a href="./README.en.md">English</a></sub>
</p>

<p align="center">
  <a href="https://gasho.app/download/"><strong>ダウンロード</strong></a> ·
  <a href="https://gasho.app/start/">ブラウザーで試す</a> ·
  <a href="https://gasho.app/docs/">ドキュメント</a> ·
  <a href="https://gasho.app">公式サイト</a> ·
  <a href="https://github.com/4rtofl/Gasho.Epic/issues">Issues</a>
</p>

<p align="center">
  <a href="https://gasho.app">
    <img src="./assets/readme/hero-ja.webp" width="100%" alt="Gasho デスクトップアプリで複数の worktree と AI エージェントを並行して動かしている画面" />
  </a>
</p>

**Gasho** は、Claude Code や Codex などの AI コーディングエージェントを 1 つのアプリで並行して動かせるオープンソースのデスクトップアプリです。Rust と [GPUI](https://www.gpui.rs/) で作られており、macOS・Windows・Linux で動作します。

> [!NOTE]
> 現在配布しているのは、新機能を先に試せる **Gasho Canary** です。正式版の Gasho は今後公開する予定です。

## 主な特徴

- **自分のサブスクリプションでそのまま動く。** トークンの転売や追加課金はありません。すでにログイン済みの CLI エージェントをそのまま操作します。
- **worktree ごとに並行作業できる。** リポジトリの worktree ごとにセッションを並べ、複数のエージェントを干渉させずに進められます。
- **返事が必要なセッションがすぐ分かる。** 権限の確認・質問・計画の承認を待つセッションがホーム画面にまとまり、デスクトップ通知も届きます。
- **複数アカウントの使い分けと使用量確認。** エージェントごとの使用量と上限を見ながら、複数のアカウントを切り替えられます。Claude Code では、進行中の会話のままアカウントを切り替えられます。
- **別のマシンでも動き、データは自分のサーバーを通る。** ローカルだけでなく SSH 先の常時稼働マシンでもエージェントを実行でき、手元のパソコンを閉じても作業は続きます。通信は自分の Gasho サーバー（`gasho-hub`）が中継し、Gasho の開発元には送信されません。
- **開発に必要な画面を 1 つのウィンドウに。** セッション画面から Git グラフ・ファイル閲覧と編集・組み込みターミナルを開けます。コマンドパレット（`⌘K` / `Ctrl+K`）から worktree や画面を素早く切り替えられます。
- **自動処理とプラグインで作り変えられる。** レビュー依頼・CI の失敗・時刻をきっかけにした自動起動や、カタログからのプラグイン・テーマ追加に対応しています。

## 対応エージェント

セッションを実行するマシンにインストール・ログイン済みの CLI エージェントを動かします。エージェントごとの機能差は [エージェント対応表](https://gasho.app/agents/) を参照してください。

<p>
  <a href="https://code.claude.com/docs/ja/overview"><kbd>Claude Code</kbd></a> &nbsp;
  <a href="https://github.com/openai/codex"><kbd>Codex</kbd></a> &nbsp;
  <a href="https://antigravity.google/"><kbd>Antigravity</kbd></a> &nbsp;
  <a href="https://github.com/QwenLM/qwen-code"><kbd>Qwen Code</kbd></a>
</p>

## インストール

アプリ（Gasho Canary）を入れて開くと、セットアップが始まります。`gasho-daemon` はアプリが入れます。別のマシンで動かすときの Gasho サーバー（`gasho-hub`）も、アプリの中から入れられます。

### アプリを入れる

最新のビルドは [ダウンロードページ](https://gasho.app/download/) または [GitHub Releases](https://github.com/4rtofl/Gasho.GPUI/releases/latest) から取得できます。

| OS | ダウンロード | 備考 |
| --- | --- | --- |
| **macOS**（Apple シリコン） | [`gasho-canary-darwin-arm64.dmg`](https://gasho.4rtofl.org/gpui/latest/gasho-canary-darwin-arm64.dmg) | 署名・Apple 公証済み。開いて `Gasho Canary.app` をアプリケーションフォルダーへ入れます |
| **Windows**（x64） | [`gasho-canary-windows-x64.msi`](https://github.com/4rtofl/Gasho.GPUI/releases/latest/download/gasho-canary-windows-x64.msi) | 開くと入り、スタートメニューから始められます。管理者の権限は要りません。署名がまだ無いので、SmartScreen の「Windows によって PC が保護されました」が出ることがあります。「詳細情報」→「実行」の順に押すと進みます |
| **Linux**（x86_64） | [`gasho-canary-linux-x64.AppImage`](https://gasho.4rtofl.org/gpui/latest/gasho-canary-linux-x64.AppImage) | Ubuntu 22.04 / Debian 12 以降（X11・Wayland）。`chmod +x` で実行の許可を付けて開きます。Vulkan ドライバーが必要です |

Windows の MSI は、アプリを自分のフォルダーに入れます。初めて開いたとき（または次のサインインのとき）に、同梱の gasho-daemon も入り、それからはサインインのたびに始まります。取り除くときは、Windows の設定の「アプリ」で Gasho Canary をアンインストールします。MSI が入れた gasho-daemon も一緒に消え、MSI より前に自分で入れた gasho-daemon と、設定と記録は残ります。セッションのターミナルが動いているあいだは取り除けないので、先にセッションを終えます。展開するだけの [`gasho-gpui-windows-x64.zip`](https://github.com/4rtofl/Gasho.GPUI/releases/latest/download/gasho-gpui-windows-x64.zip) もあります。

### コマンドで入れる

パッケージの名前は `gasho-canary` です。どれにも `gasho-daemon` が同梱されています。新しい版は、1 日 1 回まとめて反映されます。取り除いても、設定と記録は残ります。

apt・dnf・pacman のリポジトリとパッケージは、次の鍵で署名しています。

```
ED77 0E49 0FC3 11E8 BBF6  4E4F 2BB6 856A D7C8 B44B
```

#### Homebrew（Mac・Linux）

```sh
brew install --cask 4rtofl/tap/gasho-canary
```

Mac では、アプリが自分で更新します。Linux では `brew update && brew upgrade --cask gasho-canary` で更新します。取り除くときは `brew uninstall --cask gasho-canary` を流します。Linux の Homebrew は、標準の場所（`/home/linuxbrew/.linuxbrew`）に入れたものを使います。

Mac で dmg や zip から入れた Gasho Canary がすでに `/Applications` にあると、上のコマンドは止まります。`brew install --cask --adopt 4rtofl/tap/gasho-canary` を流すと、今のアプリを置き換えずに、そのまま Homebrew で扱えるようになります。

#### Ubuntu・Debian（apt）

```sh
sudo mkdir -p /etc/apt/keyrings
curl -fsSL https://gasho.4rtofl.org/gpui/gasho.asc | sudo tee /etc/apt/keyrings/gasho.asc >/dev/null
echo "deb [arch=amd64 signed-by=/etc/apt/keyrings/gasho.asc] https://gasho.4rtofl.org/gpui/apt gasho main" |
  sudo tee /etc/apt/sources.list.d/gasho.list
sudo apt update
sudo apt install gasho-canary
```

Ubuntu 22.04 / Debian 12 以降で使えます。更新は `sudo apt update && sudo apt upgrade`、取り除くときは `sudo apt remove gasho-canary` です。

#### Fedora（dnf）

```sh
sudo curl -fsSL -o /etc/yum.repos.d/gasho.repo https://gasho.4rtofl.org/gpui/gasho.repo
sudo dnf install gasho-canary
```

初めて入れるときに、鍵を取り込んでよいかを尋ねられます。フィンガープリントが上と同じことを確かめてください。更新は `sudo dnf upgrade`、取り除くときは `sudo dnf remove gasho-canary` です。

#### Arch Linux（pacman）

```sh
curl -fsSL https://gasho.4rtofl.org/gpui/gasho.asc | sudo pacman-key --add -
sudo pacman-key --lsign-key ED770E490FC311E8BBF64E4F2BB6856AD7C8B44B
printf '\n[gasho]\nSigLevel = Required\nServer = https://gasho.4rtofl.org/gpui/arch/$arch\n' |
  sudo tee -a /etc/pacman.conf
sudo pacman -Syu gasho-canary
```

更新は `sudo pacman -Syu`、取り除くときは `sudo pacman -R gasho-canary` です。

#### AppImage

AppImage は、実行の許可を付けて開きます。アプリが自分で更新します。

```sh
curl -fLO https://gasho.4rtofl.org/gpui/latest/gasho-canary-linux-x64.AppImage
chmod +x gasho-canary-linux-x64.AppImage
./gasho-canary-linux-x64.AppImage
```

FUSE（`fusermount3`。Ubuntu では `fuse3` に入っています）で動きます。FUSE の無いマシンでは、`./gasho-canary-linux-x64.AppImage --appimage-extract-and-run` で開けます。取り除くときは、ファイルと、アプリが置いたメニューの項目を消します。

```sh
rm gasho-canary-linux-x64.AppImage ~/.local/share/applications/gasho-gpui-canary.desktop
rm ~/.local/share/icons/hicolor/256x256/apps/gasho-gpui-canary.png
```

#### tar.gz・AppImage から乗り換える（Linux）

apt・dnf・pacman・Homebrew で入れたあとに、前の実行ファイル（または AppImage）と、前のアプリが置いたメニューの項目を消します。設定と記録はそのまま使えます。項目を残すと、apt・dnf・pacman では、新しく入れたほうがメニューに出ないことがあります。

```sh
rm -f ~/.local/share/applications/gasho-gpui-canary.desktop
rm -f ~/.local/share/icons/hicolor/256x256/apps/gasho-gpui-canary.png
```

前のアプリも使い続けるときは、消さなくてかまいません。Homebrew では、メニューに両方の項目が出ます。apt・dnf・pacman では、どちらも同じ名前の項目なので 1 つだけ出ます。前のアプリを次に開いたときから、パッケージのほうを開く項目になります。

### はじめてのセットアップ

アプリを開いて「始める」を押し、「セットアップの方法」で使い方に合うほうを選びます。

- **クイックセットアップ：このコンピューターだけで使う。** アプリが同じマシンの `gasho-daemon` に直接つながります。Gasho サーバーも登録コードも要りません。
- **サーバーセットアップ：別のマシンでエージェントを動かす、複数の端末から使う。** エージェントを動かすマシンを SSH で追加し、そのうち 1 台を「中継サーバー」（`gasho-hub`）に選びます。アプリが、中継サーバーと各マシンの `gasho-daemon` を入れて、この端末も登録します。SSH で入れられるのは、macOS と Linux のマシンです。

どちらでも、続けてエージェント・Git・GitHub CLI のインストールとログインができます。クイックセットアップで始めたあとでも、サーバーセットアップはいつでもできます。Gasho サーバーがすでにあるときは、「Gasho サーバーを構築済み？」を押して、アドレスと登録コードを入れます。

### サーバーをコマンドで入れる（Mac / Linux）

アプリの中のセットアップを使わずに、`gasho-hub` と `gasho-daemon` をコマンドで入れることもできます。

```sh
# 1. Gasho サーバーをインストールして登録コードを発行
curl -fsSL https://gasho.4rtofl.org/hub/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
gasho-hub pair

# 2. gasho-daemon をインストール（<登録コード> を上で発行したコードに置換）
curl -fsSL https://gasho.4rtofl.org/daemon/install.sh |
  sh -s -- --server http://127.0.0.1:7742 --code <登録コード>
gasho-daemon hooks install

# 3. アプリ用の登録コードをもう 1 回発行し、起動した Gasho Canary に入力
gasho-hub pair
```

詳しい手順や Linux の必要ライブラリ、リモートマシン（SSH・Tailscale）の構成は [クイックスタート](https://gasho.app/docs/) を参照してください。インストール前に操作感を試したい場合は、[ブラウザー体験](https://gasho.app/start/)も利用できます。

## ドキュメント

- [クイックスタート](https://gasho.app/docs/) — 導入から最初の指示送信まで
- [アプリの基本操作](https://gasho.app/docs/usage/) — worktree・確認応答・ショートカット
- [エージェントごとの違い](https://gasho.app/agents/) — Claude Code・Codex・Antigravity・Qwen Code の比較
- [自動処理](https://gasho.app/automations/) — レビュー・CI・時刻をきっかけにした起動
- [プラグイン](https://gasho.app/plugins/) — カタログ一覧と自作ガイド
- [仕組み・プライバシー](https://gasho.app/how-it-works/) — データの流れとセルフホスト構成
- [よくある質問](https://gasho.app/faq/) / [トラブルシューティング](https://gasho.app/docs/troubleshooting/)

## 開発・コントリビュート

Gasho はポリレポ構成です。Issue の管理と全リポジトリ共通の決まりは [4rtofl/Gasho.Epic](https://github.com/4rtofl/Gasho.Epic) にあります。

- 貢献のルール・CI チェック：[CONTRIBUTING.md](./CONTRIBUTING.md)
- ビルド手順・設定保存先・技術メモ：[docs/development.md](./docs/development.md)
- Gasho と Gasho Canary の違い：[docs/canary.md](./docs/canary.md)
- 自動更新の仕組み：[docs/self-update.md](./docs/self-update.md)
- 実行ログ：[docs/run-log.md](./docs/run-log.md)
- リリース・署名・公証の運用：[docs/release.md](./docs/release.md)

## ライセンス

[Mozilla Public License 2.0 (MPL-2.0)](./LICENSE) で公開しています。同梱フォント（Gen Interface JP）やアイコンのライセンスは `assets/licenses/` および `LICENSES/` を参照してください。
