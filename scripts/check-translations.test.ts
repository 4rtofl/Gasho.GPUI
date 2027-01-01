// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What check-translations.ts finds in a small copy of this repository's src/, crates/core/src/ and locales/, and that this
// repository's own pass: node --test scripts/*.test.ts
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, test } from "node:test";
import { check, textsOf } from "./check-translations.ts";
import { ROOT } from "./native.ts";

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gpui-translations-"));
after(() => fs.rmSync(dir, { recursive: true, force: true }));

const SOURCES = {
  "crates/core/src/i18n.rs": `macro_rules! language {
    ($tag:literal, $name:literal) => { &[include_str!(concat!("../../../locales/", $tag, "/home.ftl"))] };
}
pub static ENGLISH: Language = language!("en", "English");
pub static JAPANESE: Language = language!("ja", "日本語");
`,
  "src/home.rs": `fn title() -> SharedString { i18n::text("home-title").into() }
fn waiting(count: usize) -> String { i18n::text_with("home-waiting", [("count", count.into())]) }
`,
  "locales/ja/home.ftl": `# The heading.
home-title = ホーム
home-waiting = 確認待ち { $count } 件
language-name-en = 英語
language-name-ja = 日本語
`,
  "locales/en/home.ftl": `# The heading.
home-title = Home
home-waiting = { $count ->
    [one] { $count } session waiting
   *[other] { $count } sessions waiting
}
language-name-en = English
language-name-ja = Japanese
`,
};

let roots = 0;

class Project {
  readonly root = path.join(dir, `root-${roots++}`);

  /** SOURCES with the records of their translations. */
  constructor() {
    for (const [file, text] of Object.entries(SOURCES)) this.write(file, text);
    assert.deepEqual(this.problems({ locked: false }), []);
  }

  write(file: string, text: string): void {
    fs.mkdirSync(path.dirname(path.join(this.root, file)), { recursive: true });
    fs.writeFileSync(path.join(this.root, file), text);
  }

  read(file: string): string {
    return fs.readFileSync(path.join(this.root, file), "utf8");
  }

  edit(file: string, from: string, to: string): void {
    assert.ok(this.read(file).includes(from), `${file} has ${from}`);
    this.write(file, this.read(file).replace(from, to));
  }

  /** As CI runs it, unless told otherwise. */
  problems(options: Parameters<typeof check>[1] = {}): string[] {
    return check(this.root, { locked: true, ...options }).problems;
  }
}

/** That there is one problem, and it says each of `says`. */
function only(problems: string[], ...says: (string | RegExp)[]): void {
  assert.equal(problems.length, 1, problems.join("\n") || "no problem");
  for (const say of says) assert.ok(typeof say === "string" ? problems[0].includes(say) : say.test(problems[0]), `${say}: ${problems[0]}`);
}

test("a text one of the languages has no translation of fails, with the text and the language", () => {
  const english = new Project();
  english.edit("locales/en/home.ftl", "home-title = Home\n", "");
  only(english.problems({ locked: false }), "home-title", "locales/en/", "ホーム");

  const japanese = new Project();
  japanese.edit("locales/ja/home.ftl", "home-title = ホーム\n", "");
  only(japanese.problems({ locked: false }), "home-title", "locales/ja/", "Home");
});

test("a Japanese text changed fails until its translations are looked at again", () => {
  const project = new Project();
  project.edit("locales/ja/home.ftl", "ホーム", "はじめの画面");
  for (const locked of [true, false, true]) only(project.problems({ locked }), "home-title", "locales/en/", "--still-fits");

  project.edit("locales/en/home.ftl", "home-title = Home", "home-title = First screen");
  only(project.problems(), "locales/en/translated-from.txt", "node scripts/check-translations.ts");
  assert.deepEqual(project.problems({ locked: false }), []);
  assert.deepEqual(project.problems(), []);
});

test("a translation that still fits the Japanese changed is kept by saying so", () => {
  const project = new Project();
  project.edit("locales/ja/home.ftl", "ホーム", "ほーむ");
  assert.deepEqual(project.problems({ locked: false, stillFits: ["home-title"] }), []);
  assert.deepEqual(project.problems(), []);
});

test("a text added in every language is recorded by running it, and not running it fails", () => {
  const project = new Project();
  project.edit("src/home.rs", "fn waiting", 'fn sub() -> SharedString { i18n::text("home-sub").into() }\nfn waiting');
  project.edit("locales/ja/home.ftl", "home-waiting", "home-sub = 続き\nhome-waiting");
  project.edit("locales/en/home.ftl", "home-waiting", "home-sub = More\nhome-waiting");
  only(project.problems(), "locales/en/translated-from.txt", "node scripts/check-translations.ts");
  assert.deepEqual(project.problems({ locked: false }), []);
  assert.deepEqual(project.problems(), []);
});

test("a translation that fills in other names than the Japanese fails", () => {
  for (const [from, to, name] of [
    ["*[other] { $count }", "*[other] { $number }", "$number"],
    ["[one] { $count }", "[one] { $cuont }", "$cuont"],
    // The number is lost wherever there is more than one.
    ["*[other] { $count } sessions", "*[other] Sessions", "$count"],
  ]) {
    const project = new Project();
    project.edit("locales/en/home.ftl", from, to);
    const problems = project.problems({ locked: false });
    assert.ok(problems.length > 0, to);
    for (const problem of problems) assert.match(problem, /home-waiting.*locales\/en\//);
    assert.ok(problems.some((problem) => problem.includes(name)), problems.join("\n"));
  }
  // A form that does not say its number is a language's own way with it.
  const project = new Project();
  project.edit("locales/en/home.ftl", "[one] { $count } session", "[one] One session");
  assert.deepEqual(project.problems({ locked: false }), []);
});

test("a file of translations that cannot be read fails, with its line", () => {
  for (const [broken, says] of [
    ["home-title = { $name\n", "locales/en/home.ftl:2"],
    ["home title = Home\n", "locales/en/home.ftl:2"],
    ["home-title = Home\nhome-title = House\n", "home-title"],
  ]) {
    const project = new Project();
    project.edit("locales/en/home.ftl", "home-title = Home\n", broken);
    assert.ok(project.problems({ locked: false }).some((problem) => problem.includes(says)), broken);
  }
});

test("Japanese written in any source file fails, with its line", () => {
  for (const text of ['"保存"', 'r#"「保存」"#', "'、'", 'format!("（{name}）")', 'b"x", "\\"保存"']) {
    const project = new Project();
    for (const file of ["src/new.rs", "crates/core/src/new.rs", "crates/primitives/src/new.rs", "crates/protocol/src/new.rs", "crates/ui-kit/src/new.rs"]) {
      project.write(file, `fn save() {\n    button(${text})\n}\n`);
      only(project.problems(), `${file}:2`, "locales/ja/");
      project.write(file, "");
    }
  }
  const project = new Project();
  project.edit("src/home.rs", 'i18n::text("home-title").into()', '{ i18n::text("home-title"); "ホーム".into() }');
  only(project.problems(), "src/home.rs:1", "ホーム");
});

test("Japanese nobody is shown may be written in any source file", () => {
  const project = new Project();
  project.write(
    "src/new.rs",
    `//! 「保存」
/* 「保存」 /* 「保存」 */ 「保存」 */
fn save<'a>(name: &'a str) {
    let quote = '"'; // 「保存」
    eprintln!("保存できませんでした: {name}{quote}");
}
#[cfg(test)]
mod tests;
#[cfg(test)]
#[path = "elsewhere/cases.rs"]
mod cases;
#[cfg(all(test, target_os = "linux"))]
mod more_tests {
    const TEXT: &str = "保存";
}
#[cfg(test)]
const TEXT: [&str; 2] = ["保存", "}"];
#[test]
fn saves() {
    assert_eq!(save("保存"), "}");
}
not_shown! {
    /// Words looked for in what people write.
    const WORDS: [&str; 2] = ["費用", "時間"];
}
const COLON: char = not_shown!('：');
mod written_here {
    #[cfg(test)]
    mod tests;
}
#[cfg(test)]
mod after;
`,
  );
  for (const file of ["src/new/tests.rs", "src/new/written_here/tests.rs", "src/new/after.rs", "src/elsewhere/cases.rs"]) project.write(file, 'const TEXT: &str = "保存";\n');
  assert.deepEqual(project.problems(), []);

  project.write("src/new.rs", `${project.read("src/new.rs")}const AFTER: &str = "保存";\n`);
  only(project.problems(), "src/new.rs:33");
});

test("a text no screen asks for fails", () => {
  const project = new Project();
  project.edit("src/home.rs", 'i18n::text("home-title").into()', '"".into()');
  project.write("src/used.rs", 'fn title() { div().id("home-title"); } // home-title\n#[cfg(test)]\nmod tests { fn title() { i18n::text("home-title"); } }\n');
  only(project.problems(), "home-title", "src/");
});

test("a text asked for that no language has fails", () => {
  const project = new Project();
  project.edit("src/home.rs", '"home-title"', '"home-titel"');
  const problems = project.problems();
  assert.ok(problems.some((problem) => problem.includes("src/home.rs:1") && problem.includes("home-titel")), problems.join("\n"));
});

test("a language added is checked as the others are", () => {
  const project = new Project();
  project.edit("crates/core/src/i18n.rs", "pub static JAPANESE", 'pub static FRENCH: Language = language!("fr", "Français");\npub static JAPANESE');
  project.write("locales/fr/home.ftl", "home-title = Accueil\nlanguage-name-en = anglais\nlanguage-name-ja = japonais\n");
  const missing = project.problems({ locked: false });
  for (const says of [/home-waiting.*locales\/fr\//, /language-name-fr.*locales\/en\//, /language-name-fr.*locales\/ja\//]) {
    assert.ok(missing.some((problem) => says.test(problem)), `${says}: ${missing.join("\n")}`);
  }

  project.write("locales/fr/home.ftl", `${project.read("locales/fr/home.ftl")}home-waiting = { $count } en attente\nlanguage-name-fr = français\n`);
  project.write("locales/en/home.ftl", `${project.read("locales/en/home.ftl")}language-name-fr = French\n`);
  project.write("locales/ja/home.ftl", `${project.read("locales/ja/home.ftl")}language-name-fr = フランス語\n`);
  assert.deepEqual(project.problems({ locked: false }), []);
  assert.deepEqual(project.problems(), []);
  project.edit("locales/ja/home.ftl", "ホーム", "はじめの画面");
  assert.ok(project.problems().some((problem) => /home-title.*locales\/fr\//.test(problem)));
});

test("a word that is not in a language's glossary fails where the glossary lists the words it has", () => {
  const project = new Project();
  project.edit("crates/core/src/i18n.rs", "pub static JAPANESE", 'pub static TOKI_PONA: Language = language!("tok", "toki pona");\npub static JAPANESE');
  project.edit("locales/ja/home.ftl", "home-title = ホーム", "home-title = GitHub のホーム");
  project.edit("locales/en/home.ftl", "home-title = Home", "home-title = Home of GitHub");
  for (const [tag, name] of [["ja", "トキポナ"], ["en", "Toki Pona"]]) {
    project.write(`locales/${tag}/home.ftl`, `${project.read(`locales/${tag}/home.ftl`)}language-name-tok = ${name}\n`);
  }
  project.write(
    "locales/tok/home.ftl",
    `home-title = tomo GitHub
home-waiting = { $count } li wile e sina{ " " }(Gasho).
language-name-en = toki Inli
language-name-ja = toki Nijon
language-name-tok = toki pona
`,
  );
  project.write(
    "locales/tok/glossary.md",
    `# The glossary

| Japanese | toki pona |
| --- | --- |
| 小屋 | \`cabin\` |

## 単語

\`e\`・\`li\`・\`pona\`・\`sina\`・\`toki\`・\`tomo\`・\`wile\`

## 名前

- \`Gasho\`・\`Inli\`（英語）・\`Nijon\`
`,
  );
  assert.deepEqual(project.problems({ locked: false }), []);

  for (const [from, to, word] of [
    ["tomo GitHub", "tomo kijetesantakalu GitHub", "kijetesantakalu"],
    ["tomo GitHub", "Home", "Home"],
    ["tomo GitHub", "tomo ホーム", "ホーム"],
    // Only what the glossary lists, not all it says.
    ["tomo GitHub", "cabin GitHub", "cabin"],
    // A name is one where the Japanese says it.
    ["li wile e sina", "li wile e GitHub", "GitHub"],
  ]) {
    const other = project.read("locales/tok/home.ftl");
    project.edit("locales/tok/home.ftl", from, to);
    only(project.problems({ locked: false }), word, /locales\/tok\/home\.ftl:[12]/, "locales/tok/glossary.md");
    project.write("locales/tok/home.ftl", other);
    assert.deepEqual(project.problems({ locked: false }), []);
  }
});

test("a file of translations the app does not build in fails", () => {
  const project = new Project();
  project.edit("src/home.rs", "home-title", "about-title");
  for (const tag of ["en", "ja"]) {
    project.edit(`locales/${tag}/home.ftl`, tag === "en" ? "home-title = Home\n" : "home-title = ホーム\n", "");
    project.write(`locales/${tag}/about.ftl`, "about-title = Gasho\n");
  }
  only(project.problems({ locked: false }), "about.ftl", "crates/core/src/i18n.rs");
});

test("a text taken out of any one of the app's languages fails, with the text and the language", () => {
  const root = path.join(dir, "app");
  for (const folder of ["src", "locales"]) fs.cpSync(path.join(ROOT, folder), path.join(root, folder), { recursive: true });
  const tags = fs.readdirSync(path.join(root, "locales"), { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name);
  assert.equal(tags.length, 33);
  const ids = fs.readFileSync(path.join(root, "locales/ja/common.ftl"), "utf8").match(/^[a-z][\w-]*(?= =)/gm)!;
  const lost = tags.map((tag, i) => {
    const file = path.join(root, `locales/${tag}/common.ftl`);
    const text = fs.readFileSync(file, "utf8");
    const without = text.replace(new RegExp(`^${ids[i]} =.*\\n(?:[ }].*\\n)*`, "m"), "");
    assert.notEqual(without, text, `${ids[i]} is in ${tag}`);
    fs.writeFileSync(file, without);
    return `${ids[i]} is not in locales/${tag}/:`;
  });
  const { problems } = check(root, { locked: true });
  for (const say of lost) assert.ok(problems.some((problem) => problem.startsWith(say)), say);
});

test("a plain space between a number placeholder and $ fails while U+00A0 passes", () => {
  for (const bad of ["{ $count } $", '{ $count }{ " " }$', "US$ { $count }"]) {
    const project = new Project();
    project.edit("locales/en/home.ftl", "*[other] { $count } sessions", `*[other] ${bad}`);
    only(project.problems({ locked: false }), "home-waiting", "U+00A0");
  }
  for (const ok of ["{ $count }\u00A0$", "US$\u00A0{ $count }", "{ $count } $1.25"]) {
    const project = new Project();
    project.edit("locales/en/home.ftl", "*[other] { $count } sessions", `*[other] ${ok}`);
    assert.deepEqual(project.problems({ locked: false }), []);
  }
});

test("this repository passes", () => {
  assert.deepEqual(check(ROOT, { locked: true }), { problems: [], written: [] });
});

// Many of them could be `pini` (to end) or `weka` (away): 4rtofl/Gasho.Epic#1311.
test("in toki pona, what is not to be mixed up is said in other words", () => {
  const { languages } = textsOf(ROOT);
  for (const apart of [
    ["home-did-allow", "home-did-allow-always", "home-did-deny"],
    ["composer-permission-allow", "composer-permission-deny", "composer-send", "composer-send-stop"],
    ["senju-answer-once", "senju-answer-session", "senju-answer-move", "senju-ask-refuse"],
    ["senju-grant-confirm", "senju-revoke", "common-cancel"],
    ["composer-plan-auto", "composer-plan-edits", "composer-plan-revise", "composer-plan-stop"],
    ["composer-question-answer", "composer-question-stop"],
    ["composer-background-stop", "composer-background-hide", "composer-unsent-put-back", "composer-waiting-cancel"],
    ["turns-state-done", "turns-task-stop", "turns-step-stopped", "turns-steps-hide", "tabs-delete-asks"],
    ["reactions-pause", "reactions-resume", "reactions-run-now", "common-delete-now", "common-stop-doing"],
    ["dialogs-menu-delete", "dialogs-menu-rename", "dialogs-menu-unregister", "dialogs-menu-fork", "dialogs-menu-pin", "dialogs-menu-unpin"],
    ["dialogs-worktree-remove-forced", "common-delete-now", "common-cancel", "common-close"],
    ["common-paste", "common-copy", "common-cut", "common-select-all", "composer-send", "common-delete"],
    ["plugins-enable", "plugins-disable", "plugins-remove", "plugins-update"],
    ["devices-update-run", "devices-revert-run", "devices-unregister", "common-cancel"],
    ["files-save-tip", "files-overwrite", "files-stop-editing", "files-discard-and-reload", "files-terminal-end"],
    ["accounts-log-in", "accounts-log-out", "accounts-remove-now", "accounts-make-default"],
  ]) {
    const said = apart.map((id) => {
      const text = languages.get("tok")?.get(id)?.source;
      assert.ok(text, `toki pona has ${id}`);
      return text;
    });
    assert.equal(new Set(said).size, said.length, apart.map((id, i) => `${id}: ${said[i]}`).join("\n"));
  }
});

test("every agent reads the same skill on translating", () => {
  const skill = (folder: string) => fs.readFileSync(path.join(ROOT, folder, "skills/translate-texts/SKILL.md"), "utf8");
  assert.equal(skill(".claude"), skill(".agents"));
});
