<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

<p align="center">
  <a href="https://gasho.app">
    <img src="./assets/readme/logo.svg" width="76" height="76" alt="Gasho logo" />
  </a>
</p>

<h1 align="center">Gasho</h1>

<p align="center">
  <strong>A customizable, next-generation ADE (Agentic Development Environment).</strong>
</p>

<p align="center">
  <a href="https://github.com/4rtofl/Gasho.GPUI/releases"><img src="https://img.shields.io/github/v/release/4rtofl/Gasho.GPUI?label=canary&color=08C" alt="Latest release" /></a>
  <img src="https://img.shields.io/badge/license-MPL--2.0-08C" alt="License: MPL-2.0" />
  <img src="https://img.shields.io/badge/macOS%20%7C%20Windows%20%7C%20Linux-4493F8" alt="Supported platforms: macOS, Windows, Linux" />
  <a href="https://github.com/4rtofl/Gasho.GPUI"><img src="https://img.shields.io/github/stars/4rtofl/Gasho.GPUI?style=flat&label=%E2%98%85&color=08C" alt="GitHub stars" /></a>
</p>

<p align="center">
  <sub><a href="./README.md">日本語</a> · <strong>English</strong></sub>
</p>

<p align="center">
  <a href="https://gasho.app/download/"><strong>Download</strong></a> ·
  <a href="https://gasho.app/start/">Try in browser</a> ·
  <a href="https://gasho.app/docs/">Docs (ja)</a> ·
  <a href="https://gasho.app">Website</a> ·
  <a href="https://github.com/4rtofl/Gasho.Epic/issues">Issues</a>
</p>

<p align="center">
  <a href="https://gasho.app">
    <img src="./assets/readme/hero-en.webp" width="100%" alt="Gasho desktop app running multiple coding agents in parallel across Git worktrees" />
  </a>
</p>

**Gasho** is an open-source native desktop app for running AI coding agents such as Claude Code and Codex in parallel. Built with Rust and [GPUI](https://www.gpui.rs/), it runs natively on macOS, Windows, and Linux.

> [!NOTE]
> The currently distributed build is **Gasho Canary** for trying new features early. The stable **Gasho** release is planned for later.

## What you get

- **Bring your own subscriptions.** No token markups or proprietary billing—Gasho drives the CLI agents you are already signed in to.
- **Parallel Git worktrees.** Keep a dedicated session per worktree so multiple agents work side by side without colliding.
- **Never miss a prompt.** Sessions waiting for permission approval, questions, or plan confirmation surface on Home and via desktop notifications.
- **Multi-account switching & usage tracking.** Monitor rate limits and usage across accounts, and switch accounts—even mid-conversation for Claude Code.
- **Run anywhere, keep your data.** Run agents locally or on always-on SSH machines so work continues even when your laptop sleeps. Traffic is relayed through your own Gasho server (`gasho-hub`) and never sent to the Gasho developers.
- **Everything in one window.** Built-in Git graph, file viewer and editor, integrated terminal, and command palette (`⌘K` / `Ctrl+K`).
- **Automations & plugins.** Trigger agents from PR review requests, failing CI checks, or schedules, and extend the app with plugins and themes from the catalog.

## Supported Agents

Install and sign in to any of the CLI agents below on the machine where you run your sessions. See the [agent comparison](https://gasho.app/agents/) (ja) for per-agent capabilities.

<p>
  <a href="https://code.claude.com/docs/en/overview"><kbd>Claude Code</kbd></a> &nbsp;
  <a href="https://github.com/openai/codex"><kbd>Codex</kbd></a> &nbsp;
  <a href="https://antigravity.google/"><kbd>Antigravity</kbd></a> &nbsp;
  <a href="https://github.com/QwenLM/qwen-code"><kbd>Qwen Code</kbd></a>
</p>

## Install

Install the app (Gasho Canary) and open it, and its setup starts. The app installs `gasho-daemon` for you, and it can also install the Gasho server (`gasho-hub`) you need to run agents on other machines.

### Install the app

Grab the latest build from the [download page](https://gasho.app/download/) or [GitHub Releases](https://github.com/4rtofl/Gasho.GPUI/releases/latest):

| Platform | Download | Notes |
| --- | --- | --- |
| **macOS** (Apple Silicon) | [`gasho-canary-darwin-arm64.dmg`](https://gasho.4rtofl.org/gpui/latest/gasho-canary-darwin-arm64.dmg) | Signed & notarized. Open it and move `Gasho Canary.app` to Applications. |
| **Windows** (x64) | [`gasho-canary-windows-x64.msi`](https://github.com/4rtofl/Gasho.GPUI/releases/latest/download/gasho-canary-windows-x64.msi) | Open it to install, then start Gasho Canary from the Start menu. No administrator rights needed. It isn't signed yet, so SmartScreen may say "Windows protected your PC". Click **More info**, then **Run anyway**. |
| **Linux** (x86_64) | [`gasho-canary-linux-x64.AppImage`](https://gasho.4rtofl.org/gpui/latest/gasho-canary-linux-x64.AppImage) | Ubuntu 22.04 / Debian 12 or newer (X11 & Wayland). Make it executable with `chmod +x`, then open it. Requires FUSE and Vulkan drivers. |

### First-time setup

Open the app, click **Get started**, and choose the option that fits under "How to set up".

- **Quick setup: use Gasho on this computer only.** The app connects directly to `gasho-daemon` on the same machine. You don't need a Gasho server or a pairing code.
- **Server setup: run agents on other machines, or use Gasho from several devices.** Add the machines that will run your agents over SSH, and choose one of them as the "relay server" (`gasho-hub`). The app installs the relay server, installs `gasho-daemon` on each machine, and registers this device. Machines you set up over SSH must run macOS or Linux.

Either way, you can then install and log in to your agents, Git, and the GitHub CLI. If you start with Quick setup, you can still run Server setup at any time. If you already have a Gasho server, click **Already have a Gasho server?** and enter its address and a pairing code.

### Install the server with commands (Mac / Linux)

You can also install `gasho-hub` and `gasho-daemon` with commands instead of the setup in the app.

```sh
# 1. Install the Gasho server and generate a pairing code
curl -fsSL https://gasho.4rtofl.org/hub/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
gasho-hub pair

# 2. Install gasho-daemon (replace <PAIRING_CODE> with the code above)
curl -fsSL https://gasho.4rtofl.org/daemon/install.sh |
  sh -s -- --server http://127.0.0.1:7742 --code <PAIRING_CODE>
gasho-daemon hooks install

# 3. Generate a new pairing code and enter it in Gasho Canary (default URL: http://localhost:7742)
gasho-hub pair
```

Want to try the workflow before installing? Open the [interactive browser demo](https://gasho.app/start/).

## Documentation

Official user documentation is currently available in Japanese:

- [Getting Started](https://gasho.app/docs/) — Install to first prompt
- [Basic Usage](https://gasho.app/docs/usage/) — Worktrees, approvals, and shortcuts
- [Supported Agents](https://gasho.app/agents/) — Feature matrix for Claude Code, Codex, Antigravity, and Qwen Code
- [Automations](https://gasho.app/automations/) — Review, CI, and scheduled triggers
- [Plugins](https://gasho.app/plugins/) — Plugin catalog and authoring guide
- [How It Works](https://gasho.app/how-it-works/) — Architecture and self-hosted data flow
- [FAQ](https://gasho.app/faq/) / [Troubleshooting](https://gasho.app/docs/troubleshooting/)

## Development & Contributing

Gasho uses a polyrepo layout; issues and cross-repo workflows are managed in [4rtofl/Gasho.Epic](https://github.com/4rtofl/Gasho.Epic).

- Contribution guidelines & CI checks: [CONTRIBUTING.md](./CONTRIBUTING.md)
- Building from source, config paths & technical notes: [docs/development.md](./docs/development.md)
- Gasho vs. Gasho Canary: [docs/canary.md](./docs/canary.md)
- Self-update mechanism: [docs/self-update.md](./docs/self-update.md)
- Run log: [docs/run-log.md](./docs/run-log.md)
- Release process, signing & notarization: [docs/release.md](./docs/release.md)

## License

Licensed under the [Mozilla Public License 2.0 (MPL-2.0)](./LICENSE). See `assets/licenses/` and `LICENSES/` for bundled font (Gen Interface JP) and icon licenses.
