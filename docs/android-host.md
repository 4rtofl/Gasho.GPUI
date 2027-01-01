<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Android の殻との約束事（`gasho_gpui::android_host`）

Gasho Canary の画面は、Android のアプリからも使えます。Android のアプリ（[Gasho.Android](https://github.com/4rtofl/Gasho.Android)。この文書では「殻」と呼びます）は、gpui-mobile の cdylib で、`android_main` から、このリポジトリの lib（`gasho_gpui`）の画面を始めます（[4rtofl/Gasho.Epic#1767](https://github.com/4rtofl/Gasho.Epic/issues/1767)、[4rtofl/Gasho.Epic#1768](https://github.com/4rtofl/Gasho.Epic/issues/1768)）。

Android のアプリにしかできないこと（端末の名前、設定の保存、通知、バッジ、実行ログの保存）は、lib が殻に頼みます。lib は、gpui-mobile にも JNI にも依りません。ページで動くアプリの [web-host.md](web-host.md) と同じ役の約束です。

この文書と `crates/core/src/android_host.rs` を、アプリ（Gasho.GPUI）と殻（Gasho.Android）の約束の正とします。変えるときは、両方のリポジトリの作業の Issue に書いてからにします。Rust の trait なので、版の番号は持ちません。殻が参照する rev を上げたときに、合わなければ組めません。

## 始まり方

1. 殻は、`gasho_gpui::android_host::set` で、`Host` を実装したものを渡します
2. gpui-mobile の platform で `gpui::Application` を作り、`gasho_gpui::app::run` に渡します

```rust
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    let _platform = gpui_mobile::android::jni::init_platform(&app);
    let Some(platform) = gpui_mobile::android::jni::shared_platform() else {
        return;
    };
    gasho_gpui::android_host::set(MyHost::new(&app));
    gasho_gpui::app::run(gpui::Application::with_platform(platform.into_rc()), None, || {});
}
```

- `run` の 2 つめ（通らなかった更新）は、Android ではいつも `None` です。3 つめは、窓が開いたあとに 1 回呼ばれます
- 素材（アイコン）とフォントは、`run` が入れます。殻が `with_assets` を呼ぶ必要はありません。フォントは、Gen Interface JP のほかに、ページと同じく、等幅の Liberation Mono と、記号の DejaVu Sans も lib に入っています。ライセンスの文は `assets/licenses/` にあります
- 同じプロセスの中で Activity が作り直され、`android_main` がもう一度呼ばれたら、殻は `set` もやり直します。あとから渡したものが、前のものに代わります
- `set` を呼ばずに始めると、設定の読み書きと通知は「アプリの殻がホストを渡していません」で失敗します
- lib は、cargo の feature `canary` を付けて使います。付けないと、指での操作（trial の機能 `touch`）が入りません
- cargo の `[patch]` は、組むワークスペースの `Cargo.toml` のものだけが効きます。殻の `Cargo.toml` には、次の 3 つを書きます。gpui と markdown は、このリポジトリの `Cargo.toml` と同じ rev にします
  - `[patch.crates-io.gpui]`：gpui の fork（[4rtofl/gpui](https://github.com/4rtofl/gpui)）。lib は、画面の並びを左右逆にする指定（[4rtofl/Gasho.Epic#1310](https://github.com/4rtofl/Gasho.Epic/issues/1310)）など、fork にしか無い API を使うので、crates.io の gpui 0.3.0 では組めません。gpui-mobile が直接使う `gpui_renderer_wgpu` も、同じ rev の fork にします（`[patch.crates-io.gpui_renderer_wgpu]`。このリポジトリの `Cargo.toml` には無い項目です）
  - `[patch.crates-io.markdown]`：一部の Markdown で落ちる不具合の直し（[4rtofl/Gasho.Epic#1779](https://github.com/4rtofl/Gasho.Epic/issues/1779)）。書かないと、その Markdown は、書かれたままの文字で出ます
  - `[patch.crates-io.oxml-layout]`：このリポジトリの `vendor/oxml-layout`。殻では、`git` に Gasho.GPUI のリポジトリを、`rev` に殻が参照する Gasho.GPUI と同じコミットを書きます。PowerPoint の Viewer のもので、Android では組みませんが、書かないと、cargo が `icu_segmenter` の版を決められずに止まります。`vendor/oxml-drawing` は、書かなくても決まります
- gpui-mobile は、その rev の fork に合わせます。fork は、`PlatformWindow::on_hit_test_window_control` の形が crates.io の gpui 0.3.0 と違います（渡す関数が、点の `Point<Pixels>` を受け取る）
- このリポジトリの `Cargo.toml` で fork の rev を進めたら、殻が参照する Gasho.GPUI の rev を上げるときに、殻の `[patch]` も同じ rev にし、gpui-mobile も合わせます。このリポジトリの CI の `clippy (android-arm64)` は gpui-mobile を組まないので、合っていることは確かめません。それを確かめるのは、Gasho.Android の CI です

## 形

```rust
pub trait Host: Send + Sync {
    fn device_name(&self) -> String;
    fn config(&self) -> Result<Option<String>, String>;
    fn save_config(&self, json: &str) -> Result<(), String>;
    fn allow_notifications(&self) -> Allowed;
    fn notify(&self, notice: &Notice) -> Result<(), String>;
    fn on_notification_opened(&self, opened: Opened);
    fn set_badge(&self, count: usize) -> Result<(), String>;
    /// 省けます。省くと、何もしません
    fn log(&self, level: &str, from: &str, text: &str) {}
}

/// 送れる Future
pub type Allowed = Pin<Box<dyn Future<Output = Result<(), String>> + Send>>;
pub type Opened = Box<dyn Fn(String) + Send + Sync>;
```

`Err` の文は、そのまま画面に出ます。どのメソッドも、Android の main スレッドではないところから呼びます。`allow_notifications` のほかは、画面のスレッドが返りを待つので、利用者の操作を待ってはいけません。`config` と `save_config` は、画面のほかのスレッドからも呼びます。

### 端末の名前と設定

- `device_name`：登録のときに gasho-hub に送る、端末の名前（例：「Pixel 11」）。空なら、アプリは「Android」とします
- `config`：最後に保存した JSON の文字列。まだ無ければ `None`
- `save_config`：JSON を保存します。`Ok` を返したら、もう保存できていて、次の `config` が同じ文字列を返します。`Err` を返したときは、前に保存したものを残します

### 通知とバッジ

- `allow_notifications`：通知を許すかを利用者に聞きます。もう決まっていれば、聞かずに答えます。許されなければ、理由の文で `Err` にします。アプリが呼ぶときは、[web-host.md の「通知」](web-host.md#通知)と同じです
- `notify`：通知を 1 つ出します。`Notice` の `id` は通知の ID、`tag` はセッションごとの印です。同じ `tag` の通知がまだ出ていれば、置き換えます。アプリは、窓が前面に無いあいだだけ呼びます
- `on_notification_opened`：通知が押されたら、その `id` で `opened` を呼びます。どのスレッドから呼んでもかまいません。アプリが始まる前に押されたものは、登録したときに 1 回渡します。もう一度登録されたら、前の `opened` は捨てます
- `set_badge`：確認を待つセッションの数。0 で消します

前面にあるかは、窓の `is_active`（gpui の `is_window_active`）で決めます。gpui-mobile の `active_window` は、いつも `None` を返すためです。

### 実行ログ

- `log`：アプリの実行ログの 1 行（[run-log.md](run-log.md)）。`level` は `error`・`warn`・`info`・`debug` のどれか、`from` は行を書いた部分の名前、`text` は秘密を隠した文です。時刻と長さの上限は、殻が決めます。ページの [`log`](web-host.md#実行ログ) と同じ中身です
- 既定の実装は何もしないので、殻は、残すようにするまで書かなくてかまいません（残すのは [4rtofl/Gasho.Epic#2242](https://github.com/4rtofl/Gasho.Epic/issues/2242)）
- 画面のスレッドのほか、どのスレッドからも呼びます。panic したスレッドからも呼ぶので、待ったり panic したりしてはいけません。この中で crate `log` のマクロを使うと、その行は、下の `forward` に渡しても `log` には戻らず、残りません
- lib は、`app::run` の中で、最初の行（起動と版）を書き、panic を書くようにします
- 依存の crate の警告は、crate `log` の logger に届きます。logger はプロセスに 1 つで、殻が先に登録します。殻の logger は、届いた `log::Record` を `gasho_gpui::runlog::forward` にも渡します。`forward` は、警告とエラーだけを `log` に渡し、ほかは捨てます。ほかの crate の行が値を含むときは、文の代わりに、書いた場所（ファイルと行）を渡します（[run-log.md](run-log.md#残さないもの)）

## 殻を通さないもの

- 通信（HTTP と WebSocket）は、デスクトップと同じく、lib が自分でします（`crates/core/src/http/native.rs`・`crates/core/src/ws/native.rs`）。殻の `AndroidManifest.xml` には `INTERNET` の権限が要ります
- クリップボード・リンク・ファイルの選択・キーボードは、gpui の platform（gpui-mobile）に頼みます

## Android では組まないもの

自分の更新（`self_update`）とその画面（`src/ui/app_update.rs`）、デスクトップのエントリーとアイコン（`app_icon`）、窓のボタン（`src/ui/window_controls.rs`）、画像のほかのファイルを開く Viewer（`src/ui/file_viewer.rs`。自分の実行ファイルを別のプロセスで起動して読む）、プラグインのアプリで動く部分（`app_part`。wasmtime）は、Android 向けでは組みません。プラグインの画面は、ページと同じく、daemon の部分か hub の部分で描きます。

## 端末のトークン

`config` と `save_config` の JSON には、端末のトークンが入ります。殻は、ほかのアプリが読めない所（アプリの内部ストレージか Keystore で包んだもの）に置き、バックアップと端末の引き継ぎから外し、ログや記録に書きません。
