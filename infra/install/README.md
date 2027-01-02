<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# gasho-gpui-install

`https://gasho.4rtofl.org/gpui/` から gasho-gpui のリリースを返す Cloudflare Worker（[4rtofl/Gasho.Epic#1117](https://github.com/4rtofl/Gasho.Epic/issues/1117)）。4rtofl/Gasho.Hub の `infra/install`（`/hub/` を返す `gasho-hub-install`）と同じ形です。ファイルの本体は、このリポジトリの GitHub Releases（tag は、Gasho Canary が `gpui-v<版>`、Gasho（Stable）が `gpui-stable-v<版>`。[docs/release.md](../../docs/release.md)）に置き、この Worker が返します。インストーラーには、この URL だけを教えます。置き場を変えるときは、この Worker（`cloudflare.config.ts` の `env.RELEASES` と `src/install.ts`）だけを直します。

| パス | 返すもの |
|---|---|
| `/gpui/latest.json` | 最新のリリースの `manifest.json`。Gasho Canary |
| `/gpui/stable/latest.json` | `stable.json` の `gpui` の版のリリースの `manifest.json`。Gasho（Stable） |
| `/gpui/<版>/manifest.json` | その版の tag のリリースのもの（pre-release も） |
| `/gpui/<版>/gasho-gpui-<platform>.tar.gz`・`/gpui/<版>/gasho-gpui-darwin-arm64.zip`（macOS の `.app`）・`/gpui/<版>/gasho-gpui-windows-x64.zip` | `https://github.com/4rtofl/Gasho.GPUI/releases/download/<その版の tag>/<ファイル>` への 302 |
| `/gpui/<版>/gasho-canary-darwin-arm64.dmg`・`gasho-canary-linux-x64.AppImage`・`gasho-canary-linux-x64.tar.gz`・`gasho-canary-windows-x64.msi` | その版のリリースのファイルへの 302。Gasho Canary だけ |
| `/gpui/latest/<上の 4 つ>` | 最新のリリースのファイルへの 302 |
| `/gpui/apt/dists/…`・`/gpui/rpm/repodata/…`・`/gpui/arch/x86_64/gasho.*`・`/gpui/gasho.asc`・`/gpui/gasho.repo`・`/gpui/packages/<パッケージ>.json` | apt・dnf・pacman のリポジトリの目録、公開鍵、dnf の設定、出ている版。ブランチ `packages` の `repository.json` から（下） |
| `/gpui/apt/pool/<deb>`・`/gpui/arch/x86_64/<pkg.tar.zst>` | 名前の版のリリースのファイルへの 302 |
| `/gpui/rpm/packages/<rpm>`・`/gpui/arch/x86_64/<pkg.tar.zst>.sig` | リリース `gpui-packages-v<版>` のファイルへの 302 |

- 版の tag は、z が 100 以上なら `gpui-stable-v<版>`、ほかは `gpui-v<版>`。Stable の版は、切り出した Canary の z に 1 を足して 100 倍した番号（1.122.0 → 1.122.100、直しは 1.122.101）なので必ず 100 以上になり、100 未満の Canary と、版だけで見分けられる
- JSON は、Worker が GitHub から取って（GitHub のリダイレクトをたどる）200 で返す。`Content-Type` は `application/json`
- アーカイブは Worker を通さない。Worker は GitHub に問い合わせずに 302 を返し、GitHub がさらにファイルの置き場（`release-assets.githubusercontent.com`）へ 302 する。取る側は 2 段のリダイレクトをたどる。無い版・無いファイルは、たどった先で GitHub が 404 を返す
- 受け付けるのは、`x.y.z`（`/^\d{1,9}\.\d{1,9}\.\d{1,9}$/`）の版と、上のファイル名（`gasho-gpui-darwin-arm64.tar.gz`・`gasho-gpui-darwin-arm64.zip`・`gasho-gpui-linux-x64.tar.gz`・`gasho-gpui-windows-x64.zip`・Gasho Canary のパッケージ 4 つ）と、リポジトリのパスだけ。ほかは 404。メソッドは GET と HEAD だけ（ほかは 405）
- GitHub が 404 を返したものは 404。GitHub の `releases/latest` は pre-release を返さないので、pre-release しか無いあいだ（`GPUI_PRERELEASE=true`）、`/gpui/latest.json` は 404 になる。無い版も 404
- GitHub が 404 のほかの失敗を返したとき・つながらないとき・5 秒のうちにファイルを送り終えないときは、GitHub の同じファイルへの 302 を返す（`Cache-Control: no-store`。キャッシュしない）。取る側は、GitHub から直接取る。取れなかった理由はログに出す
- キャッシュ：GitHub から取ったものは、Cloudflare の Cache API に、200 は 5 分、404 は 1 分置く（キーはパス。クエリは見ない）。応答の `Cache-Control` も同じ長さ（`public, max-age=300`・`max-age=60`）。アーカイブの 302 と、受け付けないパスの 404 は `max-age=300`。そのため、新しいリリースを公開してから `/gpui/latest.json` に出るまで、最長 5 分（それまで 404 だったものは 1 分）かかる
- GitHub のトークンも secret も持たない（このリポジトリは公開）
- `install.sh` は無い。Gasho.GPUI は、インストーラーが自分のコンピューターに置く

## Gasho（Stable）の最新（`/gpui/stable/latest.json`）

- Stable の版は、4rtofl/Gasho.Epic の main の `stable.json`（`cloudflare.config.ts` の `env.STABLE`）の `gpui` を読む（[4rtofl/Gasho.Epic#1017](https://github.com/4rtofl/Gasho.Epic/issues/1017)）。トークンは持たない（Gasho.Epic は公開）。Stable のリリースを確かめてから、人が `gpui` に版を書く PR をマージすると、その版に切り替わる
- 答えは、ほかと同じくパスをキーに Cache API に置く（200 は 5 分、404 は 1 分）。`stable.json` が書き換わってから新しい版を返すまで、raw.githubusercontent.com のキャッシュ（5 分ほど）と合わせて、最長 10 分ほどかかる
- `stable.json` に `gpui` が無いあいだ・`stable.json` が無いとき・`gpui` の版のリリースが無いときは 404（1 分キャッシュ）
- `stable.json` が読めない（404 のほかの失敗・つながらない・5 秒のうちに読み終えない）、JSON のオブジェクトでない、`gpui` が `x.y.z` の版でない、z が 100 未満（Canary の版）のときは 502（キャッシュしない）。`stable.json` へは転送しない。ログに理由を出す
- 版が分かったあとに、その版の `manifest.json` を GitHub から取れないときは、上と同じく、GitHub のその版の `manifest.json` への 302 を返す
- `/gpui/latest.json` は `stable.json` を読まない。GitHub の `releases/latest` を返すので、Stable のリリースには latest の印を付けない

## apt・dnf・pacman のリポジトリ

`src/repository.ts` が答えます（[4rtofl/Gasho.Epic#2168](https://github.com/4rtofl/Gasho.Epic/issues/2168)）。作る側は `scripts/repository.ts` で、[docs/release.md](../../docs/release.md) にあります。

- 目録は互いを署名やハッシュで指すので、別々の版が混じらないよう、1 つのファイル `repository.json`（`cloudflare.config.ts` の `env.PACKAGES`）から返す。Worker は 5 分キャッシュし、応答の `Cache-Control` は 1 分にする
- `repository.json` が読めないときは、最後に読めたもの（7 日まで）で答える。それも無ければ 502。まだ何も出していないあいだは 404
- パッケージの置き場は、ファイルの名前の版だけで決める。古い目録を持つ人が頼む前の版も、GitHub にあるかぎり取れる
- pacman は、パッケージを GitHub から取ったあと、`.sig` をこの Worker の元の URL の隣に取りに来る

## デプロイの手順

4rtofl.org の Cloudflare に入れる人が流します。Cloudflare には、`infra/install` で `npm install` をしてから、`npx cf auth login` でログインしておきます（wrangler のログインは引き継がれません）。`cf build` が中で wrangler を呼ぶので、`wrangler` も依存に残しています。

`gasho.4rtofl.org` の DNS のレコード（`AAAA` `gasho` `100::`、Proxied）は、gasho-daemon の Worker（4rtofl/Gasho.Daemon の `infra/install`）のために作ってあるので、作らなくてよいです。この Worker は、同じ host の `/gpui/` の route を足すだけです。

```sh
cd infra/install
npm install
npx cf deploy
```

route（`gasho.4rtofl.org/gpui/*`、zone `4rtofl.org`）は `cloudflare.config.ts` の `triggers` に書いてあるので、deploy で付きます。ほかの Worker の route（`/daemon/*`・`/hub/*`・`/web/*`・`/senju/*`）とは重ならないので、そちらは触りません。`workers.dev` には出しません（`workersDev: false`）。`npx cf observability tail --worker gasho-gpui-install` を開いておくと、要求と、GitHub が 404 のほかを返したときのログが見られます。

デプロイしたら、次で確かめます。

```sh
curl -fsSL https://gasho.4rtofl.org/gpui/latest.json   # 最新のリリースの manifest.json
curl -s -w '%{http_code}\n' https://gasho.4rtofl.org/gpui/stable/latest.json   # stable.json の gpui の版の manifest.json。gpui が無いあいだは 404
v=$(curl -fsSL https://gasho.4rtofl.org/gpui/latest.json | node -e 'process.stdin.on("data", (d) => console.log(JSON.parse(d).version))')
curl -sI "https://gasho.4rtofl.org/gpui/$v/gasho-gpui-linux-x64.tar.gz"   # 302 と Location
curl -fsSL -o x.tar.gz "https://gasho.4rtofl.org/gpui/$v/gasho-gpui-linux-x64.tar.gz" && shasum -a 256 x.tar.gz   # manifest.json の sha256 と同じ
curl -sI "https://gasho.4rtofl.org/gpui/$v/gasho-gpui-darwin-arm64.zip"   # 302 と Location（macOS の .app）
```

## 手元で動かす

```sh
npm install
npx cf dev        # http://localhost:8787/gpui/latest.json などで、本物の GitHub から取って返す
```

`npx cf dev` は Cloudflare へのログインが要りません（手元の workerd で動く）。キャッシュは `.cloudflare/` に置かれます。

## テスト

```sh
npm test
```

Node.js 24 の組み込みのテストで動かします（`npm install` は要らない）。CI では `.github/workflows/ci.yml` の `install-worker` の job が流します。

`src/index.ts` は Worker の入り口（`export default`）だけにし、中身は `src/install.ts` に置きます。Workers は入り口のモジュールの export を全部 handler と見なすので、定数などを export すると起動しません。
