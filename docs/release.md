<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# リリース

リリースは 2 つあります。15 分ごとに出る Gasho Canary（タグ `gpui-v<版>`。すぐ下）と、人が Canary の版を選んで切り出す Gasho（Stable。タグ `gpui-stable-v<版>`。下の「[Gasho（Stable）を出す](#gashostableを出す)」）です。ファイルの名前と作り方は同じで、plan のあとのビルドと公開の job も共有します（`.github/workflows/release-build.yml`）。

4rtofl/Gasho.Daemon と同じ形で、4rtofl/Gasho.Epic の main の submodule `Gasho.GPUI` が指すコミット（gitlink）から GitHub Releases に公開します（4rtofl/Gasho.Epic#232）。main に PR が入っても、Gasho.Epic の PR がマージされて gitlink が進むまでは公開しません。公開したリリースは、`https://gasho.4rtofl.org/gpui/` の Worker（[infra/install](../infra/install/README.md)）が返します。`/gpui/latest.json` が最新のリリースの `manifest.json`、`/gpui/<版>/manifest.json` がその版のもの、`/gpui/<版>/<アーカイブ>` がその版のアーカイブです。

- `.github/workflows/release.yml` は `workflow_dispatch` で起動します（4rtofl/Gasho.Epic の `infra/release-trigger` の Worker が 15 分ごとに起動する。Actions の画面から手でも起動できる）。`scripts/release.ts` が gitlink を読み、版を決めます。gitlink が読めないときは止まります
- 出すコミットの macOS の確かめ（main への push で流れる `macos.yml`）が通っているときだけ、ビルドして公開します。結果は `plan` の job が、出すものを決めたあとに続けて読みます（`scripts/macos-ci.ts`）。まだ終わっていなければその回は公開せず、落ちていれば失敗で終わります。結果が無いときだけ、リリースの中で同じ確かめを流します（`.github/workflows/macos-gate.yml`）。job は 1 つごとにランナーの空きを待つので、ふつうの回で通るのは `plan`・`native`・`release` の 3 つだけにしています（4rtofl/Gasho.Epic#1797）。詳しくは [CONTRIBUTING.md の「macOS の確かめ」](../CONTRIBUTING.md#macos-の確かめ)にあります
- 版は main にコミットしません。gitlink のコミットにそのままタグ `gpui-v<版>` を付け、タグだけを push します。版はビルドの前に `Cargo.toml` の `[workspace.package]` と `Cargo.lock` の `gasho-gpui`・`gasho-gpui-core`・`gasho-gpui-primitives`・`gasho-gpui-protocol`・`gasho-gpui-ui-kit` に書き込むだけなので、main のソースの版は古いままです（タグが優先）。PR でも版を変えません
- 版の `x.y` は、4rtofl/Gasho.Epic の `versions.json` の系列に揃えます。最初のリリースと、系列が上がったときは `<系列>.0`。系列が同じなら、前のタグから gitlink のコミットまでに `src`・`crates`・`Cargo.toml`・`Cargo.lock` などが変わったときだけ `z` を 1 上げます（試験だけの `crates/core/tests`・`crates/primitives/tests`・`crates/test-support` は数えません）。系列が前のタグより古いときや、`versions.json` が読めないときは止まります
- 前のタグが gitlink のコミットの祖先でないとき（gitlink がタグより古いとき）は、何も公開せずに成功で終わります
- gitlink のコミットがこの仕組みより前のとき（その `scripts/release.ts` が `GASHO_GITLINK_URL` を読まないとき）も、何も公開せずに成功で終わります。plan のあとの job は gitlink のコミットのスクリプトを動かすので、古いものだと版を main にコミットしてしまうためです
- リリースの本文には、前のタグからの PR と、わかれば gitlink を進めた Gasho.Epic の PR とその Issue を書きます
- タグを push したのに公開できなかった版は、次の起動でその版だけを公開します
- マシンごとに、その OS のランナーで `scripts/native.ts` が `cargo build --release --locked --features canary` します（`GASHO_NATIVE_FEATURES=canary`、[canary.md](canary.md)。Gasho（Stable）は `canary` なしで組みます）。darwin-arm64 の `gasho-gpui` は、そのあと Developer ID で署名し、公証に通します（下の「署名」）。同じ `gasho-gpui` から `scripts/app.ts` が `Gasho Canary.app` を組み、同じように署名と公証をして、Mac の上で zip にします。`scripts/pack.ts` が `dist/release/` に次のファイルを作り、`scripts/check-release.ts` が大きさ・SHA-256・中身を確かめます。`gasho-gpui.exe` は PE のヘッダーとリソースを読み、サブシステムが GUI であること、版の情報（製品名 `Gasho Canary` と版）と ID 1 のアイコンがあることも確かめます。どのアーカイブも、出すほうのアプリのものかを確かめます。macOS と Linux の `gasho-gpui` は中に埋めたアイコンの絵で、Windows は製品名で、`.app` は名前と bundle id でも見分け、もう片方のアプリのものが混じると通しません
  - `gasho-gpui-darwin-arm64.tar.gz`・`gasho-gpui-linux-x64.tar.gz`（`gasho-gpui` と、同梱のフォントとアイコンなどの使用許諾 `licenses/gen-interface-jp-OFL.txt`・`licenses/noto-emoji-OFL.txt`・`licenses/foxit-fonts-BSD.txt`・`licenses/adobe-cmaps-BSD.txt`・`licenses/jpeg-encoder-IJG.txt`・`licenses/carlito-OFL.txt`・`licenses/caladea-Apache.txt`・`licenses/gelasio-OFL.txt`・`licenses/liberation-OFL.txt`・`licenses/selawik-OFL.txt`・`licenses/noto-OFL.txt` が入る）
  - `gasho-gpui-darwin-arm64.zip`（`Gasho Canary.app` が 1 つ入る。`manifest.json` の `platforms` では `darwin-arm64-app`）。Mac では、これを使います
  - `gasho-gpui-windows-x64.zip`（`gasho-gpui.exe` と、同じ 11 の使用許諾が入る）
  - `manifest.json`（版と、ファイルごとの名前・SHA-256・大きさ）
- Gasho Canary のリリースには、人が入れるためのパッケージも足します（4rtofl/Gasho.Epic#2168）。上の 4 つのファイルの名前と、`manifest.json` の今までの項目は変えません。Gasho（Stable）のリリースには入れず、混じると `scripts/check-release.ts` が通しません
  - `gasho-canary-darwin-arm64.dmg`（`Gasho Canary.app` と、アプリケーションフォルダへのリンク）。`scripts/native.ts` が、Mac の上で `scripts/dmg.ts` で作ります
  - `gasho-canary-linux-x64.AppImage`（`manifest.json` の `platforms` では `linux-x64-appimage`。アプリは、これで自分を更新します）・`gasho-canary_<版>_amd64.deb`・`gasho-canary-<版>-1.x86_64.rpm`・`gasho-canary-<版>-1-x86_64.pkg.tar.zst`・`gasho-canary-linux-x64.tar.gz`（Homebrew の cask が使う）。linux-x64 の native の job が、ビルドのあとに `scripts/packages.ts` で作ります。deb・rpm・pacman は [nfpm](https://nfpm.goreleaser.com/) で、AppImage は squashfs と [type2-runtime](https://github.com/AppImage/type2-runtime) で組みます。どちらも版と SHA-256 を `scripts/packages.ts` に書いて固定しています
  - `gasho-canary-windows-x64.msi`（`manifest.json` の `platforms` では `windows-x64-msi`。MSI で入れたアプリは、これで自分を更新します）。下の「Windows の MSI」
  - どれにも、そのとき最新の gasho-daemon を `gasho-daemon/` に入れます（`scripts/daemon.ts`。4rtofl/Gasho.Daemon の最新の GitHub Release の `manifest.json` にある大きさと SHA-256 で確かめる）。Mac の zip と dmg の中身は同じ `.app` なので、zip にも入ります。場所は、Linux と Windows の MSI ではプログラムの隣、Mac の `.app` では `Contents/Resources/` です。アプリのクイックセットアップ（[canary.md](canary.md) の quick-setup）が、gasho-daemon の無いマシンでここから入れます（`crates/core/src/server_setup/this_machine.rs` の `came_with`）。gasho-daemon だけが新しくなっても、アプリのリリースは出ません
  - deb・rpm・pacman のパッケージは、`/usr/lib/gasho-canary/`・`/usr/bin/gasho-canary`・デスクトップのエントリー・アイコンだけを置き、スクリプトを持ちません。Gasho のものは `gasho` の名前になるので、両方を入れられます
  - プログラムの隣の `installed-by` に、何で入れたか（`apt`・`dnf`・`pacman`・`brew`・`msi`・`appimage <ID>`）が書いてあり、アプリはこれで更新のしかたを決めます（[self-update.md](self-update.md)）
  - 配る前に、`.github/workflows/packages.yml` が、Ubuntu 22.04・24.04・Fedora・Arch Linux のコンテナで、入れる・開く・同梱の gasho-daemon を動かす・取り除くを確かめます（`scripts/check-install.ts`）。パッケージに関わる PR で流れ、必須のチェックではありません
- Windows の MSI（4rtofl/Gasho.Epic#2169）は、windows-x64 の native の job が、ビルドのあとに `scripts/msi.ts` で作ります。道具は、GitHub の Windows のランナーに初めから入っている WiX Toolset 3.14 です（MS-RL。MSI の中には入りません）。署名はしていません
  - 利用者ごとに、管理者の権限なしで `%LOCALAPPDATA%\Programs\Gasho Canary\` へ入れ、スタートメニューに項目を置きます
  - MSI は、サインインのときにアプリ（`--msi-put`）を動かす設定（レジストリーの `Run`）を書きます。アプリは、そのときと、入れたあと初めて開いたときに、同梱の gasho-daemon を `gasho-daemon install` で利用者のフォルダーに入れ、サインインで始まるようにします。入っている gasho-daemon が同じか新しいときは、何もしません。1 つの MSI につき 1 回だけで、済むとアプリの隣に `put-gasho-daemon` を置きます。初めて入れるときは、印のファイル `brought-gasho-daemon` も置き、まだ済んでいない段（導入か、サインインの設定）を中に書きます。途中で失敗したときは、次のサインインか、次にアプリを開いたときに、残りをやり直します。サインインの設定を利用者が消していたら、次の MSI でも付け直しません。そのとき、直接の接続か登録に使っている gasho-daemon は、入れると設定が戻るので、更新もしません（画面から更新できます）
  - MSI の中からは gasho-daemon を始めません。Windows Installer は、自分が起動したプログラムとその子に、利用者が作ったジャンクションをたどらせないので（ProcessRedirectionTrustPolicy）、そこから始めた gasho-daemon は、`current` も、セッションのフォルダーの中のジャンクションも読めなくなります
  - 取り除く前に、アプリ（`--msi-remove`）が、印があるときだけ `gasho-daemon uninstall` を動かします。セッションのターミナルが動いていると断られ、MSI は何も取り除かずに止まります。MSI は自分が置いたファイルと、空になったフォルダーだけを消します。どちらの処理も `crates/core/src/server_setup/msi.rs` にあります
  - Windows Installer の版は `x.y.z` の `y` が 255 までなので、MSI の中の版は `1.190.0` なら `1.0.19000` のように書き換えます（`msiVersion`）。Windows の「インストールされているアプリ」には、Windows Installer の項目を隠し、MSI が本当の版の項目を書きます
  - Windows Server は、既定では、管理者でない利用者の MSI をすべて断ります（[DisableMSI](https://learn.microsoft.com/en-us/windows/win32/msi/disablemsi)）。GitHub のランナーも Windows Server なので、`msi.yml` は、そのマシンだけこの設定を 0 にして確かめます
  - `.github/workflows/msi.yml` が、管理者でない使い捨ての利用者で、入れる・サインインの設定から動かす・セッションを使う・更新する・取り除くを確かめます（`scripts/check-msi.ts`）。MSI に関わる PR で流れ、必須のチェックではありません
- Mac では、`gasho-gpui-darwin-arm64.zip` を展開し、`Gasho Canary.app` をアプリケーションフォルダに入れて開きます。`gasho-gpui-darwin-arm64.tar.gz` の裸の `gasho-gpui` を Finder から開くと、アプリのウィンドウと一緒に Terminal のウィンドウが開きます（4rtofl/Gasho.Epic#1441）。tar.gz は、すでに配った Gasho.Installer のために残しています。その Installer は、展開した先の一番上に `gasho-gpui` があることを当てにしているので、中身の形を変えません
- `Gasho Canary.app` の実行ファイルは `Contents/MacOS/gasho-gpui`、`CFBundleIdentifier` は `crates/core/src/edition.rs` の `BUNDLE_ID`（`org.4rtofl.gasho-gpui-canary`）、版はリリースの版です。アイコンと、同じ 11 の使用許諾は `Contents/Resources/` に入ります。`scripts/check-release.ts` は、`Info.plist` の値、実行ファイルとその実行の権限、アイコン、使用許諾、署名のどれかが欠けたか違う `.app` を通しません
- アーカイブには provenance（artifact attestations）を付けます。`gh attestation verify <アーカイブ> -R 4rtofl/Gasho.GPUI` で確かめられます
- linux-x64 は、Ubuntu 22.04 とそれより新しい Ubuntu で動きます（要るライブラリーは `libxkbcommon-x11-0` と Vulkan のドライバー）。新しい Ubuntu で組んだ実行ファイルは、その glibc の版を要し、古い Ubuntu では起動しないので、ubuntu:22.04 のコンテナ（glibc 2.35）で組みます。glibc 2.35 より新しい版を要する `gasho-gpui` は、`scripts/check-release.ts` が通しません（`scripts/elf.ts`）。PR の CI も同じコンテナで組み、できた `gasho-gpui` を Ubuntu 22.04 と 24.04 で起動して確かめます（`ci.yml` の `launch`）

### apt・dnf・pacman のリポジトリと Homebrew の tap

Gasho Canary のパッケージは、署名して `https://gasho.4rtofl.org/gpui/` の apt・dnf・pacman のリポジトリと、Homebrew の tap（4rtofl/homebrew-tap）から配ります（4rtofl/Gasho.Epic#2168）。入れ方は [README](../README.md#コマンドで入れる) にあります。

- `.github/workflows/repositories.yml` が 1 日 1 回、最新のリリースを反映します（`scripts/repository.ts`）。`release.yml` と同じく、4rtofl/Gasho.Epic の `infra/release-trigger` の Worker が `workflow_dispatch` で起動します（リリースとは別の Cron）。GitHub Actions の `schedule` は、4rtofl のリポジトリでは動かないので使いません。手でも `gh workflow run repositories.yml -R 4rtofl/Gasho.GPUI` で流せます。動くのは main だけで、PR と fork からは動きません
- 署名して変わるもの（署名の入った rpm と、pacman の `.sig`）は、リリース `gpui-packages-v<版>` に置きます。deb と pacman のパッケージは、アプリのリリースのものをそのまま使います
- 目録・公開鍵・cask は、ブランチ `packages` の `repository.json` の 1 ファイルにまとめます。最後の 1 コミットで全部が切り替わるので、途中で失敗しても前の版のまま使え、次の回がはじめからやり直します。前の版に戻すときは、このブランチのコミットを revert します（次の回が、また最新を反映します）
- 署名するのは、`release-build.yml` が作ったと `gh attestation verify` で確かめたファイルだけです。署名の job は、どこにも書き込めない権限で動き、公開は鍵を持たない別の job がします
- 目録は Worker が `repository.json` から答え、パッケージは GitHub のリリースへ 302 します（[infra/install](../infra/install/README.md)）
- 反映の前に、`.github/workflows/check-repositories.yml` が、README のコマンドをそのまま Ubuntu 22.04・24.04・Fedora・Arch Linux・Homebrew のコンテナで流して確かめます（`scripts/check-repository.ts`）。使い捨ての鍵と、代わりの小さいパッケージを使い、中身を変えたものが断られることも見ます。必須のチェックではありません

要る設定は、environment `packages`（使えるブランチを main だけにする）の次の secret です。入れるのは人です（エージェントは鍵の値を扱わない）。無いあいだは、warning を出して何もしません。

| secret | 中身 |
| --- | --- |
| `GASHO_PACKAGES_KEY` | 署名の秘密鍵（`gpg --armor --export-secret-keys` の出力）。フィンガープリントが `ED770E490FC311E8BBF64E4F2BB6856AD7C8B44B` でなければ止まる |
| `GASHO_PACKAGES_PASSPHRASE` | 秘密鍵のパスフレーズ |
| `GASHO_TAP_KEY` | 4rtofl/homebrew-tap に書き込める SSH の秘密鍵（deploy key） |

Gasho（Stable）のパッケージを足すときは、`scripts/repository.ts` の `APPS` に足します。名前は `gasho` になり、同じリポジトリに並べられます。

Gasho Canary のリリースに要る設定は、次の Variable と、署名の secret（下の「公開に要る設定」）です（タグは `GITHUB_TOKEN` で push するので、deploy key は要りません）。

- Variable `GPUI_PRERELEASE`：`true` の間は pre-release として公開します

スクリプトは Node.js 24 だけで動きます（npm のパッケージは使いません）。

```sh
node --test scripts/*.test.ts     # スクリプトのテスト（CI の scripts）
node scripts/native.ts            # このマシンの分を native/ に build する（Mac では GASHO_NATIVE_FEATURES=canary で .app も作る）
node scripts/packages.ts          # native/linux-x64/ の Gasho Canary から Linux のパッケージを作る（patchelf・squashfs-tools・rpm・zstd が要る。リリースと同じ ubuntu:22.04 で流す）
node scripts/check-install.ts <パッケージ>  # 使い捨てのコンテナで、入れて、開いて、取り除く（このマシンにソフトを入れるので、手元では流さない）
node scripts/pack.ts              # native/ の分から dist/release/ を作る
node scripts/check-release.ts     # dist/release/ を確かめる（GASHO_NATIVE_REQUIRED=1 で 3 つのマシンの分と .app を、Gasho Canary ではパッケージも求める）
node scripts/check-launch.ts <gasho-gpui>   # 偽の gasho-hub につないで起動し、つなぎ、窓を開き、動き続けるかを確かめる
node scripts/release.ts plan      # 次に公開する版を見る（gh が要る。GASHO_GITLINK_URL で gitlink を、GASHO_VERSIONS_URL で versions.json を差し替えられる）
WHAT=cut CANARY=1.122.3 node scripts/stable.ts plan   # その Canary を切り出せるか、出る版は何かを見る（何も変えない。先に git fetch --tags origin）
WHAT=fix node scripts/stable.ts plan                  # stable の直しから出る版を見る
```

## Gasho（Stable）を出す

Gasho（Stable）は、公開済みの Gasho Canary の版を人が選び、手で動かす `.github/workflows/stable.yml` で出します（4rtofl/Gasho.GPUI#776）。`stable` ブランチは 1 本だけで、切り出すたびに、選んだ Canary のタグのコミットへ付け替えます。版の計算と断る条件は `scripts/stable.ts` にあります。

版は、Canary の `z` に 1 を足して 100 倍した番号です。`1.122.0` を切り出すと `1.122.100`、`1.122.3` なら `1.122.400` で、その直しは `1.122.401` から `1.122.499` までです。`z` が 100 以上の版はいつも Stable なので、Canary の番号とは重なりません。

### 切り出す

```sh
gh workflow run stable.yml -R 4rtofl/Gasho.GPUI -f what=cut -f canary=1.122.3
```

1. 版を確かめ、だめなら何も変えずに失敗します。断るのは、公開されていない版、コミットが 4rtofl/Gasho.Epic の main の gitlink の履歴に無い版、今の Stable より古い版（同じ版も）、`z` が 100 以上の版、`scripts/stable.ts` が無かったころの版（ビルドの job は、切り出すコミットのスクリプトを動かすため）です
2. 出すコミットの macOS の確かめが通っていることを、Gasho Canary のリリースと同じく `plan` の job で確かめます（[CONTRIBUTING.md の「macOS の確かめ」](../CONTRIBUTING.md#macos-の確かめ)）。まだ終わっていなければ、何も変えずに失敗するので、終わってから同じ版でもう一度動かします。落ちていれば止まり、結果が無ければ、この run の中で確かめます（`macos-gate.yml`）
3. `stable` を、選んだ版のコミットへ付け替えます。前の Stable に直しが入っていて早送りできないときも付け替えます。前の Stable のコミットは、`gpui-stable-v…` のタグに残ります。`stable` にマージしたのにまだ出していない直しがあると、run に warning が出ます。今の Stable で出した直しがあるときも、その題を並べた warning が出ます（すぐ下の「出した直しの warning が出たら」）
4. Gasho を 3 つの OS でビルドし、タグ `gpui-stable-v<版>` を付けて公開します。GitHub の latest の印だけを付けません（アプリ・Installer・Worker が、latest を Gasho Canary として読むため）。下書きにも pre-release にもせず、Variable `GPUI_PRERELEASE` は効きません
5. 出たアプリを確かめてから、4rtofl/Gasho.Epic の `stable.json` の `gpui` にその版（`"gpui": "1.122.400"`）を書く PR を人が出し、マージします。それまで、`https://gasho.4rtofl.org/gpui/stable/latest.json` は前の Stable を返します（[Gasho.Epic の「リリース」](https://github.com/4rtofl/Gasho.Epic/blob/main/docs/release.md)）

`stable` を付け替えたあとのビルドで失敗したときは、「Re-run failed jobs」か、同じ版の `cut` をもう一度流します。

**出した直しの warning が出たら。** 並んだ直しが、選んだ Canary に入っているかを 1 つずつ確かめます。入っていない直しは、新しい Stable から消えます。`stable` の直しは main の直しとは別のコミットで、同じ直しかを確かに見分けられないので、入っている直しも並びます。切り出しは止まりません。動かす前に手元で `WHAT=cut CANARY=1.122.3 node scripts/stable.ts plan` を流すと、同じ warning を先に見られます。

1. 題の番号の PR（`stable` への PR）を開き、本文に書いてある main の PR の番号を見ます
2. その番号が、選んだ Canary の履歴にあるかを見ます。何か出れば、入っています

   ```sh
   git fetch --tags origin
   git log --oneline --fixed-strings --grep='(#<main の PR の番号>)' gpui-v1.122.3
   ```

3. 入っていない直しがあれば、`stable` を付け替える前（`move` の job の前）なら run を取り消し、その直しが入った Canary を選び直します。付け替えたあとなら、切り出しを終わりまで流し、下の「急ぎの直しを出す」の手順で同じ直しを出し直して、`stable.json` には直しの入った版を書きます

### 急ぎの直しを出す

1. 直しを先に main に入れます
2. それを `stable` へ cherry-pick する PR を出します。sub-issue は main の PR で閉じるので、本文には `Closes` でなく、main に入った PR の番号を書きます。自動ではマージされないので、必須のチェックが通ったら人がマージします。macOS に関わる直しなら、マージの前に、そのブランチで `macos.yml` を流して確かめます（`gh workflow run macos.yml -R 4rtofl/Gasho.GPUI --ref <ブランチ>`）

   ```sh
   git fetch origin
   git switch -c fix/<sub-issue の番号>-<短い名前>-stable origin/stable
   git cherry-pick -x <main に入ったコミット>
   git push -u origin HEAD
   gh pr create -R 4rtofl/Gasho.GPUI --base stable --assignee @me
   ```

3. 直しを出します。前の Stable のあとに `stable` に入った直しから、`z` を 1 上げた版が出ます。直しが無ければ、何も出さずに成功で終わります。`ci.yml` も `macos.yml` も `stable` への push では流れず、直しのコミットには macOS の結果が無いので、出す前に、この run の中で確かめます。落ちたら、何も出しません

   ```sh
   gh workflow run stable.yml -R 4rtofl/Gasho.GPUI -f what=fix
   ```

4. 切り出しの 5 と同じように、確かめてから、`stable.json` の `gpui` を新しい版にする PR を人が出し、マージします

1 つの切り出しから出せる直しは 99 回までです。100 回目は、次の Canary の番号に届くので断ります。タグは付いたのに公開できなかった版は、同じ版の `cut` か、次の `fix` が、先にその版を公開します。

### 人が設定するもの

最初の切り出しの前に、リポジトリの管理者が次の 3 つを設定します。エージェントは鍵の値を扱いません。`stable` ブランチは、最初の切り出しが作るので、先に作りません。

1. **main のルールセットの bypass から Deploy keys を外す。** ルールセットの bypass は「どれかの deploy key」にまとめて効きます。外さないと、次に作る鍵で main にも直に push できてしまいます。Canary のリリースは deploy key を使いません
2. **`stable` を付け替える鍵を作る。** 書き込みのできる deploy key を作り、秘密鍵を Actions の secret `STABLE_DEPLOY_KEY` に入れます。`stable.yml` の、`stable` を付け替える job だけが使います。無いと、切り出しは `stable` を変える前に止まります

   ```sh
   dir=$(mktemp -d)
   ssh-keygen -q -t ed25519 -N '' -C gasho-gpui-stable -f "$dir/key"
   gh repo deploy-key add "$dir/key.pub" -R 4rtofl/Gasho.GPUI --title "stable を付け替える" --allow-write
   gh secret set STABLE_DEPLOY_KEY -R 4rtofl/Gasho.GPUI < "$dir/key"
   rm -r "$dir"
   ```

3. **`stable` のルールセットを作る。** main と同じく、PR（squash だけ）と必須のチェック（`fmt`・`clippy (linux-x64)`・`test (linux-x64)`・`windows-x64`）を求め、削除と早送りでない push を止めます。`epic-approved` は求めません（sub PR の bot は、既定のブランチへの PR だけを見るため）。bypass は Deploy keys だけにします。macOS のチェックは入れません。PR では流れないので、入れると `stable` への PR がマージできなくなります。代わりに、出す前に `stable.yml` が確かめます

   ```sh
   gh api -X POST repos/4rtofl/Gasho.GPUI/rulesets --input - <<'JSON'
   {
     "name": "stable",
     "target": "branch",
     "enforcement": "active",
     "conditions": { "ref_name": { "include": ["refs/heads/stable"], "exclude": [] } },
     "bypass_actors": [{ "actor_id": null, "actor_type": "DeployKey", "bypass_mode": "always" }],
     "rules": [
       { "type": "creation" },
       { "type": "deletion" },
       { "type": "non_fast_forward" },
       { "type": "pull_request", "parameters": { "allowed_merge_methods": ["squash"], "dismiss_stale_reviews_on_push": true, "require_code_owner_review": false, "require_last_push_approval": false, "required_approving_review_count": 0, "required_review_thread_resolution": false } },
       { "type": "required_status_checks", "parameters": { "strict_required_status_checks_policy": false, "required_status_checks": [
         { "context": "fmt", "integration_id": 15368 },
         { "context": "clippy (linux-x64)", "integration_id": 15368 },
         { "context": "test (linux-x64)", "integration_id": 15368 },
         { "context": "windows-x64", "integration_id": 15368 }
       ] } }
     ]
   }
   JSON
   ```

署名の secret（下の「公開に要る設定」）は、Gasho Canary と同じものを使います。

## アプリが自分で更新する

配ったアプリは、起動したときと 1 時間ごとに、自分の新しいリリースを調べ、あれば端末の画面の「GPUI」のカードと、サイドバーの「端末」の印で知らせます（Gasho Canary では、設定の「端末」の Gasho App のカードと、サイドバーの「設定」の印）。カードの「<版> に更新」を押し、確認で「更新する」を押すと、落として確かめ、自分を置き換えて開き直します。新しい版が起動しなければ、前の版に戻します。Gasho と Gasho Canary は、それぞれのリリースだけを見ます。流れと、版をまたいで守ることは [self-update.md](self-update.md) にあります。`cargo build` で組んだアプリは調べません（`scripts/native.ts` の release のビルドが、調べるように組みます）。

## 署名

リリースの darwin-arm64 の gasho-gpui は、Apple の Developer ID Application の証明書で署名し、Apple の公証（notarization）に通して出します（4rtofl/Gasho.Epic#1161）。gasho-hub（4rtofl/Gasho.Hub）・gasho-daemon（4rtofl/Gasho.Daemon）と同じ形です。linux-x64 と windows-x64 の成果物は変わりません。

- 署名：`scripts/native.ts` が、ビルドのあとに `scripts/sign.ts` で、使い捨てのキーチェーンに証明書を入れ、`codesign --force --options runtime --timestamp --identifier org.4rtofl.gasho-gpui` で署名する。hardened runtime と Apple のタイムスタンプが付く
- 署名の条件（`codesign -d -r-`）は、識別子と Team ID で決まる形（`identifier "org.4rtofl.gasho-gpui" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] /* exists */ and certificate leaf[field.1.2.840.113635.100.6.1.13] /* exists */ and certificate leaf[subject.OU] = <Team ID>`）になる。版をまたいで同じで、証明書を作り直しても変わらない。`sign.ts` は、この形（Team ID は `APPLE_TEAM_ID`）と、`codesign -dv --verbose=4` の `flags=0x10000(runtime)`・`Authority=Developer ID Application: …`・`Timestamp=…` を確かめ、違えば止まる
- 公証：gasho-gpui を zip にまとめて `xcrun notarytool submit --wait`（App Store Connect API のキー）に出し、Accepted でなければ `notarytool log` を出して止まる。単体のプログラムには公証の ticket を staple できないので、Gatekeeper は起動のときにネットで公証を確かめる。tarball の名前と中身は変わらない
- `Gasho Canary.app`（Stable では `Gasho.app`）：gasho-gpui と一緒に、同じ証明書・hardened runtime・タイムスタンプで署名する。識別子は `org.4rtofl.gasho-gpui-canary`（`Gasho.app` は `org.4rtofl.gasho-gpui`）で、署名の条件も同じ形になる。公証は gasho-gpui と 1 つの提出にまとめ、`.app` には `xcrun stapler staple` で ticket を付けるので、ネットにつながらない Mac でも開ける。zip は `ditto` で作り、release の job（Linux）はその zip をそのまま写す（署名と権限が崩れない）
- `gasho-canary-darwin-arm64.dmg`：公証の済んだ `Gasho Canary.app` から作り、dmg にも同じ証明書で署名し（識別子は `org.4rtofl.gasho-gpui-canary.dmg`）、別の提出で公証に通して、ticket を付ける。`scripts/check-release.ts` は、dmg を開いて中の `.app` を zip のものと同じように確かめ、dmg には `codesign --verify --strict`・`stapler validate`・`spctl --assess --type open --context context:primary-signature` を流す
- 同梱の gasho-daemon は、Gasho.Daemon のリリースが Developer ID で署名し公証に通したものを、署名し直さずにそのまま入れる。識別子と署名の条件が変わると、利用者のフォルダーに写したものに macOS が出す許可（画面の収録など）がやり直しになるため。`.app` の署名は、これをリソースとして封をする。`scripts/check-release.ts` が、プログラムごとに `codesign --verify --strict` と `codesign --check-notarization` を流す
- release-build.yml の native の job（darwin-arm64）は、6 つの secret を、ビルドして署名する step にだけ渡す。署名したものは、同じ job でリリースと同じ形の tarball と `.app` の zip にし、`scripts/check-release.ts`（`GASHO_SIGNING_REQUIRED=developer-id`）で確かめる。`.app` は、zip から出したものが `codesign --verify --strict`・`stapler validate`・`spctl --assess` を通ることも確かめる。release の job は Linux で、codesign が無いため
- secret（下の「公開に要る設定」）が 1 つでも無いと、gasho-gpui はリンカーが付けた ad-hoc 署名のまま、`Gasho Canary.app` は `codesign --sign -` の ad-hoc 署名で出て（リンカーの署名は実行ファイルだけのもので、そのまま `.app` に入れると壊れた署名になるため）、native の job に `gasho-gpui is not signed with Developer ID` の warning が出る（足りない secret の名前だけを出す）。6 つがそろっているのに署名か公証に失敗すると、リリースは止まる
- entitlement は、プラグインの app の部分を wasmtime で動かすための `com.apple.security.cs.allow-jit` と `com.apple.security.cs.allow-unsigned-executable-memory` だけを、gasho-gpui と `.app` の両方に、どちらのアプリでも同じように付ける（`scripts/gasho-gpui.entitlements`。wasmtime を含むのは Gasho Canary だけ）。wasmtime はコードを置くメモリを `MAP_JIT` なしで確保するので、`allow-jit` だけだと、SIP が有効な Mac では、component を動かしたときに macOS が gasho-gpui を止める（4rtofl/Gasho.Epic#1319）。そのほかは、gasho-gpui は実行時にコードを作らず（Metal のシェーダーはビルドのときに作る）、システムのほかのライブラリを読み込まず、`DYLD_*` の環境変数を使わない。窓を開くこと、gasho-hub への通信（外への接続は App Sandbox でないので entitlement が要らない）、通知（notify-rust が macOS の通知センターに出す）も、hardened runtime のままできる
- macOS の CI（`darwin-check.yml` の `darwin-arm64` の job。main への push と、リリースの前に流れる）には Apple の secret を渡さない。`GASHO_SIGNING=trial` で、その場で作って捨てる証明書を使い、同じく hardened runtime を付けて（タイムスタンプなし、公証なし）署名し、tarball にして `GASHO_SIGNING_REQUIRED=trial` で確かめる。その tarball から出した gasho-gpui を `scripts/check-launch.ts` で起動し、偽の gasho-hub に `/api/health`・`/api/me`・`/ws/client` でつなぎ、窓を開き、動き続けることを確かめる。`Gasho Canary.app` も同じように署名して zip にし、`codesign --verify --strict` で確かめ、zip から出した `.app` の中の実行ファイルを起動する。そのあと、`Gasho.app` でも同じことをする。`GASHO_SIGNING=ad-hoc` なら、secret が無いときと同じ ad-hoc 署名にし、warning も出さない
- その CI は、cargo test の分を使って数分で作れるよう、`GASHO_NATIVE_PROFILE=dev` の dev ビルドに署名する。署名と確かめの道は release と同じで、違うのはビルドの profile だけ。`GASHO_NATIVE_PROFILE` は CI（`darwin-arm64` と、起動を確かめる linux-x64 を作る `test (linux-x64)`）だけが使い、release-build.yml では付けない（release ビルドに署名する）

出たものは、Mac で次のように確かめます。

```sh
codesign -dv --verbose=4 gasho-gpui     # Authority=Developer ID Application: …・flags=0x10000(runtime)・Timestamp=…
codesign -d -r- gasho-gpui              # 上の条件
spctl -a -vvv -t install gasho-gpui     # ブラウザーで落として展開したものを、Gatekeeper が受け入れる
codesign --verify --strict --verbose=2 "Gasho Canary.app"        # .app の署名が崩れていない（Stable は Gasho.app）
xcrun stapler validate "Gasho Canary.app"                        # 公証の ticket が付いている
spctl --assess --type execute --verbose=4 "Gasho Canary.app"     # accepted・source=Notarized Developer ID
spctl --assess --type open --context context:primary-signature --verbose=4 gasho-canary-darwin-arm64.dmg   # accepted・source=Notarized Developer ID
xcrun notarytool history --key AuthKey_<Key ID>.p8 --key-id <Key ID> --issuer <Issuer ID>   # 提出が Accepted
```

## 公開に要る設定

署名と公証には、次の 6 つの Actions の secret が要ります。4rtofl の組織の secret で、Gasho.Hub・Gasho.Daemon・Gasho.Senju・Gasho.GPUI に渡します（4 つで同じ secret を使う）。release-build.yml（Gasho Canary と Gasho の両方が使う）は、darwin-arm64 の native の job の、ビルドして署名する step にだけ渡します。入れるのは人です（エージェントは鍵の値を扱わない）。

| secret | 中身 |
|---|---|
| `APPLE_DEVELOPER_ID_P12` | Developer ID Application の証明書と秘密鍵の .p12 を base64 にしたもの |
| `APPLE_DEVELOPER_ID_PASSWORD` | その .p12 のパスワード |
| `APPLE_TEAM_ID` | Apple Developer のチームの Team ID（10 文字） |
| `APPLE_NOTARY_KEY` | App Store Connect API のチームのキー（`AuthKey_<Key ID>.p8`）の中身の文 |
| `APPLE_NOTARY_KEY_ID` | そのキーの Key ID |
| `APPLE_NOTARY_ISSUER_ID` | App Store Connect API の Issuer ID |

証明書とキーの作り方と、secret の入れ方は、[Gasho.Hub の README の「公開に要る設定」](https://github.com/4rtofl/Gasho.Hub#公開に要る設定)にあります。組織の secret の渡し先にリポジトリを足すときは、4rtofl の Settings → Secrets and variables → Actions で、それぞれの secret の Repository access に足します。`gh` なら、値に触れずに渡し先だけを足せます。

```sh
repo=$(gh api repos/4rtofl/Gasho.GPUI -q .id)
for name in APPLE_DEVELOPER_ID_P12 APPLE_DEVELOPER_ID_PASSWORD APPLE_TEAM_ID APPLE_NOTARY_KEY APPLE_NOTARY_KEY_ID APPLE_NOTARY_ISSUER_ID; do
  gh api -X PUT "orgs/4rtofl/actions/secrets/$name/repositories/$repo"
done
```

.p12・.p8・そのパスワードがあれば、Gasho の名前でプログラムに署名し、公証に出せます。secret の値は、リポジトリや成果物に置きません。証明書を作り直したとき（期限は 5 年）は、`APPLE_DEVELOPER_ID_P12` と `APPLE_DEVELOPER_ID_PASSWORD` だけを入れ替えます。署名の条件は変わりません。
