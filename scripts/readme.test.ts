// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// 4rtofl/Gasho.GPUI#1284's completion conditions: Gasho.Installer is given up (4rtofl/Gasho.Epic#2170), so the READMEs
// say to install the app and to go on with its own setup, in the words its screens have. node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

const read = (file: string) => readFileSync(new URL(`../${file}`, import.meta.url), "utf8");

/** What the setup's screens say for `id` in the language `lang`. */
function said(lang: string, id: string): string {
  const text = new RegExp(`^${id} = (.+)$`, "m").exec(read(`locales/${lang}/setup.ftl`))?.[1];
  assert.ok(text, `locales/${lang}/setup.ftl has no ${id}`);
  return text;
}

const READMES = [
  ["README.md", "ja", "\n## インストール\n"],
  ["README.en.md", "en", "\n## Install\n"],
] as const;

for (const [file, lang, heading] of READMES) {
  const install = () => {
    const [, after] = read(file).split(heading);
    assert.ok(after, `${file} has no heading of the installation`);
    return after.split("\n## ")[0];
  };

  test(`${file} does not say to install with Gasho Installer`, () => {
    assert.doesNotMatch(read(file), /Gasho[ .]Installer/i);
  });

  test(`${file} says how to set up other machines in the app, and one computer alone`, () => {
    for (const id of ["setup-start", "setup-method", "setup-quick", "setup-servers", "setup-relay"]) {
      const words = said(lang, id);
      assert.ok(install().toLowerCase().includes(words.toLowerCase()), `“${words}” (${id}) is not there`);
    }
    assert.match(install(), /SSH/);
  });

  test(`${file} has the packages a person installs, and says the MSI is not signed`, () => {
    for (const name of ["gasho-canary-darwin-arm64.dmg", "gasho-canary-windows-x64.msi", "gasho-canary-linux-x64.AppImage"]) {
      assert.ok(install().includes(`/${name})`), name);
    }
    assert.match(install(), /SmartScreen/);
  });
}

// What is left in docs/ is of the apps Gasho.Installer put in already: the locks it holds, and the archive it reads.
test("docs/ does not send anyone to Gasho Installer", () => {
  for (const name of readdirSync(new URL("../docs/", import.meta.url), { recursive: true, encoding: "utf8" })) {
    if (!name.endsWith(".md")) continue;
    assert.doesNotMatch(read(`docs/${name}`), /Gasho Installer|4rtofl\/Gasho\.Installer\/releases/i, name);
  }
});
