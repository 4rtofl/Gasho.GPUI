# 立体の描画の控え

カードの立体（`card-*`）と Viewer の 3D モデル（`viewer-*`）を、2 つの描画を 1 つにまとめる前のコード（コミット `513eef4cac878dc2b7e8ddd525cf337118e02f15`）で描いた絵です（4rtofl/Gasho.GPUI#1243）。まとめたあとも同じ絵になることを、次の 2 つの試験が確かめます。

- `crates/core/tests/suite/reply_visual_scene.rs` の `solids_are_drawn_as_before_they_were_drawn_as_the_viewer_s_models`
- `src/ui/file_viewer/model/tests.rs` の `a_model_is_drawn_as_before_it_was_drawn_as_a_card_s_solids`

どれも幅 80、高さ 60 で、1 画素は青・緑・赤・隠す度合いの 4 バイトです。見るときは、ImageMagick で PNG にします。

```sh
convert -size 80x60 -depth 8 bgra:card-helix.bgra -background gray -flatten -scale 400% card-helix.png
```

見た目をわざと変えるときは、環境変数 `GASHO_KEEP_PICTURES=1` を付けてこの 2 つの試験を流すと、そのときの絵に置き換わります。
