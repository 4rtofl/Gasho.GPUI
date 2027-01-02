// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

import { bindings, defineConfig, triggers } from "cf/config";

// gasho.4rtofl.org/gpui/ から、gasho-gpui のリリース（4rtofl/Gasho.GPUI の GitHub Releases）を返す。README.md を参照
export default defineConfig({
	worker: {
		name: "gasho-gpui-install",
		compatibilityDate: "2026-11-01",
		entrypoint: "src/index.ts",
		workersDev: false,
		observability: {
			enabled: true,
		},
		// /gpui/ の外は、この Worker では受けない。gasho.4rtofl.org の DNS（proxy あり）は先に作ってある
		triggers: [
			triggers.fetch({
				pattern: "gasho.4rtofl.org/gpui/*",
				zone: "4rtofl.org",
			}),
		],
		env: {
			// リリースの置き場。置き場を変えるときは、ここと src/install.ts だけを直す
			RELEASES: bindings.text("https://github.com/4rtofl/Gasho.GPUI/releases"),
			// Gasho（Stable）の版（4rtofl/Gasho.Epic#1017）。gpui の版のリリースを /gpui/stable/latest.json で返す。トークンは持たない（公開）
			STABLE: bindings.text("https://raw.githubusercontent.com/4rtofl/Gasho.Epic/main/stable.json"),
			// apt・dnf・pacman のリポジトリの目録（4rtofl/Gasho.Epic#2168）。scripts/repository.ts が、ブランチ packages に書く
			PACKAGES: bindings.text("https://raw.githubusercontent.com/4rtofl/Gasho.GPUI/packages/repository.json"),
		},
	},
});
