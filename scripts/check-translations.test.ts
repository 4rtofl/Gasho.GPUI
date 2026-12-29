// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What check-translations.ts finds in a small copy of this repository's src/, crates/core/src/ and locales/, committed to a git repository
// of its own, and that this repository's own pass: node --test scripts/*.test.ts
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, test } from "node:test";
import { check } from "./check-translations.ts";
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
  "src/old.rs": 'const OLD: &str = "まだ移していない文";\n',
  "locales/not-moved.txt": "# The files not moved yet.\nsrc/old.rs\n",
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

  /** SOURCES with the records of their translations, committed as main. */
  constructor() {
    for (const [file, text] of Object.entries(SOURCES)) this.write(file, text);
    this.git("init", "--quiet", "--initial-branch=main");
    this.commit();
    assert.deepEqual(this.problems({ locked: false }), []);
    this.commit();
  }

  git(...args: string[]): void {
    const as = ["-c", "user.name=test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false"];
    execFileSync("git", [...as, ...args], { cwd: this.root, stdio: "pipe" });
  }

  commit(): void {
    this.git("add", "--all");
    this.git("commit", "--quiet", "--message=main");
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

  /** As CI runs it, against main, unless told otherwise. */
  problems(options: Parameters<typeof check>[1] = {}): string[] {
    return check(this.root, { locked: true, base: "main", ...options }).problems;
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

test("Japanese written in a source file not on the list fails, with its line", () => {
  for (const text of ['"保存"', 'r#"「保存」"#', "'、'", 'format!("（{name}）")', 'b"x", "\\"保存"']) {
    const project = new Project();
    for (const file of ["src/new.rs", "crates/core/src/new.rs"]) {
      project.write(file, `fn save() {\n    button(${text})\n}\n`);
      only(project.problems(), `${file}:2`, "locales/ja/");
      project.write(file, "");
    }
  }
  const listed = new Project();
  listed.edit("src/old.rs", "まだ", "もう一つ、まだ");
  assert.deepEqual(listed.problems(), []);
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
`,
  );
  for (const file of ["src/new/tests.rs", "src/elsewhere/cases.rs"]) project.write(file, 'const TEXT: &str = "保存";\n');
  assert.deepEqual(project.problems(), []);

  project.write("src/new.rs", `${project.read("src/new.rs")}const AFTER: &str = "保存";\n`);
  only(project.problems(), "src/new.rs:18");
});

test("a file added to the list of those not moved fails", () => {
  const project = new Project();
  project.write("src/new.rs", 'const NEW: &str = "保存";\n');
  project.write("locales/not-moved.txt", `${project.read("locales/not-moved.txt")}src/new.rs\n`);
  only(project.problems(), "src/new.rs", "locales/not-moved.txt");
  project.commit();
  assert.deepEqual(project.problems(), [], "main has it already");
});

test("what moved to gasho-gpui-core at once stays on the list, and nothing else is added with it or after it", () => {
  const project = new Project();
  project.write("src/later.rs", 'const LATER: &str = "あとで";\n');
  project.write("locales/not-moved.txt", `${project.read("locales/not-moved.txt")}src/later.rs\n`);
  project.commit();

  const move = (name: string) => {
    project.write(`crates/core/src/${name}`, project.read(`src/${name}`));
    fs.rmSync(path.join(project.root, "src", name));
  };
  move("old.rs");
  only(project.problems({ locked: false, base: "main" }).filter((problem) => problem.includes("old.rs")), "crates/core/src/old.rs:1");
  project.write("locales/not-moved.txt", "# The files not moved yet.\ncrates/core/src/old.rs\nsrc/later.rs\n");
  assert.deepEqual(project.problems(), []);

  project.write("crates/core/src/new.rs", 'const NEW: &str = "保存";\n');
  project.edit("locales/not-moved.txt", "src/later.rs", "crates/core/src/new.rs\nsrc/later.rs");
  only(project.problems(), "crates/core/src/new.rs is added");
  fs.rmSync(path.join(project.root, "crates/core/src/new.rs"));
  project.edit("locales/not-moved.txt", "crates/core/src/new.rs\n", "");
  project.commit();

  move("later.rs");
  project.edit("locales/not-moved.txt", "\nsrc/later.rs", "\ncrates/core/src/later.rs");
  only(project.problems(), "crates/core/src/later.rs is added");
});

test("a file that came to main past the check can be put on the list", () => {
  const project = new Project();
  project.write("src/new.rs", 'const NEW: &str = "保存";\n');
  project.commit();
  only(project.problems(), "src/new.rs:1");
  project.write("locales/not-moved.txt", `${project.read("locales/not-moved.txt")}src/new.rs\n`);
  assert.deepEqual(project.problems(), []);
});

test("a file whose texts are moved leaves the list", () => {
  const project = new Project();
  project.write("src/old.rs", "");
  only(project.problems(), "locales/not-moved.txt", "node scripts/check-translations.ts");
  assert.deepEqual(project.problems({ locked: false }), []);
  assert.equal(project.read("locales/not-moved.txt"), "# The files not moved yet.\n");
  assert.deepEqual(project.problems(), []);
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

test("a file of translations the app does not build in fails", () => {
  const project = new Project();
  project.edit("src/home.rs", "home-title", "about-title");
  for (const tag of ["en", "ja"]) {
    project.edit(`locales/${tag}/home.ftl`, tag === "en" ? "home-title = Home\n" : "home-title = ホーム\n", "");
    project.write(`locales/${tag}/about.ftl`, "about-title = Gasho\n");
  }
  only(project.problems({ locked: false }), "about.ftl", "crates/core/src/i18n.rs");
});

test("this repository passes", () => {
  assert.deepEqual(check(ROOT, { locked: true, base: "HEAD" }), { problems: [], written: [] });
});

test("every agent reads the same skill on translating", () => {
  const skill = (folder: string) => fs.readFileSync(path.join(ROOT, folder, "skills/translate-texts/SKILL.md"), "utf8");
  assert.equal(skill(".claude"), skill(".agents"));
});
