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

### GUI インストーラーでまとめて入れる

手元のパソコンと SSH 先のマシンにまとめて導入する場合は、**[Gasho Installer](https://gasho.app/download/)** を使います。アプリ（Gasho Canary）・Gasho サーバー・`gasho-daemon` を順に設定できます。

### アプリ単体をダウンロードする

最新のビルドは [ダウンロードページ](https://gasho.app/download/) または [GitHub Releases](https://github.com/4rtofl/Gasho.GPUI/releases/latest) から取得できます。

| OS | ダウンロード | 備考 |
| --- | --- | --- |
| **macOS**（Apple シリコン） | [`gasho-canary-darwin-arm64.dmg`](https://github.com/4rtofl/Gasho.GPUI/releases/latest/download/gasho-canary-darwin-arm64.dmg) | 署名・Apple 公証済み。開いて `Gasho Canary.app` をアプリケーションフォルダーへ入れます |
| **Windows**（x64） | [`gasho-canary-windows-x64.msi`](https://github.com/4rtofl/Gasho.GPUI/releases/latest/download/gasho-canary-windows-x64.msi) | 開くと入り、スタートメニューから始められます。管理者の権限は要りません。署名はまだありません |
| **Linux**（x86_64） | [`gasho-canary-linux-x64.AppImage`](https://github.com/4rtofl/Gasho.GPUI/releases/latest/download/gasho-canary-linux-x64.AppImage) | Ubuntu 22.04 / Debian 12 以降（X11・Wayland）。`chmod +x` で実行の許可を付けて開きます。Vulkan ドライバーが必要です |

Linux では、[GitHub Releases](https://github.com/4rtofl/Gasho.GPUI/releases/latest) の deb・rpm・pacman のパッケージも使えます。ファイルのあるフォルダーで、次のように入れます。

```sh
sudo apt install ./gasho-canary_*_amd64.deb              # Ubuntu・Debian
sudo dnf install ./gasho-canary-*.x86_64.rpm             # Fedora
sudo pacman -U ./gasho-canary-*-x86_64.pkg.tar.zst       # Arch Linux
```

AppImage は FUSE（`fusermount3`。Ubuntu では `fuse3` に入っています）で動きます。FUSE の無いマシンでは、`./gasho-canary-linux-x64.AppImage --appimage-extract-and-run` で開けます。

Windows の MSI は、アプリと gasho-daemon を自分のフォルダーに入れ、サインインのときに gasho-daemon が始まるようにします。取り除くときは、Windows の設定の「アプリ」で Gasho Canary をアンインストールします。MSI が入れた gasho-daemon も一緒に消え、MSI より前に自分で入れた gasho-daemon と、設定と記録は残ります。セッションのターミナルが動いているあいだは取り除けないので、先にセッションを終えます。展開するだけの [`gasho-gpui-windows-x64.zip`](https://github.com/4rtofl/Gasho.GPUI/releases/latest/download/gasho-gpui-windows-x64.zip) もあります。

Linux で取り除くときは、パッケージなら `sudo apt remove gasho-canary`・`sudo dnf remove gasho-canary`・`sudo pacman -R gasho-canary` を流します。AppImage なら、ファイルと、アプリが置いたメニューの項目を消します。どちらでも、設定と記録は残ります。

```sh
rm gasho-canary-linux-x64.AppImage ~/.local/share/applications/gasho-gpui-canary.desktop
rm ~/.local/share/icons/hicolor/256x256/apps/gasho-gpui-canary.png
```

### はじめてのセットアップ（Mac / Linux 1 台で始める場合）

Gasho アプリは、同じマシンまたはリモートマシンで動く Gasho サーバー（`gasho-hub`）と `gasho-daemon` に接続して動作します。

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
- リリース・署名・公証の運用：[docs/release.md](./docs/release.md)

## ライセンス

[Mozilla Public License 2.0 (MPL-2.0)](./LICENSE) で公開しています。同梱フォント（Gen Interface JP）やアイコンのライセンスは `assets/licenses/` および `LICENSES/` を参照してください。
