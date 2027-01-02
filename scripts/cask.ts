// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The cask of Homebrew's tap 4rtofl/homebrew-tap (4rtofl/Gasho.Epic#2168), which repository.ts writes for each version:
//
//   brew install --cask 4rtofl/tap/gasho-canary
//
// On macOS it puts the app of the .dmg in the Applications folder, which goes on to update itself (`auto_updates`: `brew
// upgrade` leaves it alone). On Linux it unpacks the archive that packages.ts makes for Homebrew, and `brew upgrade` gets
// the next version: the app says so (place.rs). Homebrew puts the command, the desktop entry and the icon, and takes them
// away again; the settings go only with `--zap`. The entry and the icon have a name of Homebrew's own: where the app wrote
// its (app_icon.rs), started from an archive or an AppImage, Homebrew would refuse to put a file, and it is not ours to take.
import { homebrewId, type MacApp, packageFiles } from "./app.ts";

/** Where the Worker of infra/install answers. */
export const BASE = "https://gasho.4rtofl.org/gpui";

/** The cask of `app`: `sha256` is of its .dmg and of the archive for Homebrew on Linux. */
export function cask(app: MacApp, version: string, sha256: { dmg: string; brew: string }): string {
  const files = packageFiles(app, version);
  const config = app.id.replace("gasho-gpui", "gpui");
  return `# Written by 4rtofl/Gasho.GPUI (scripts/cask.ts) for each version: change it there.
cask "${app.package}" do
  version "${version}"
  sha256 arm:          "${sha256.dmg}",
         x86_64_linux: "${sha256.brew}"

  on_macos do
    url "${BASE}/#{version}/${files.dmg}"

    auto_updates true
    depends_on arch: :arm64

    app "${app.bundle}"

    zap trash: "~/Library/Application Support/gasho/${config}.json"
  end
  on_linux do
    url "${BASE}/#{version}/${files.brew}"

    depends_on arch: :x86_64

    binary "${app.package}/gasho-gpui", target: "${app.package}"
    artifact "${app.package}/${app.id}.desktop",
             target: "#{Dir.home}/.local/share/applications/${homebrewId(app)}.desktop"
    artifact "${app.package}/${app.id}.png",
             target: "#{Dir.home}/.local/share/icons/hicolor/256x256/apps/${homebrewId(app)}.png"

    zap trash: "~/.config/gasho/${config}.json"
  end

  name "${app.name}"
  desc "App to run AI coding agents side by side"
  homepage "https://gasho.app/"
end
`;
}
