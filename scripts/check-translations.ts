// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// Checks that the texts of the screens are in every language (crates/core/src/i18n.rs, locales/<tag>/<screen>.ftl), without building
// the app, in the required check fmt (.github/workflows/ci.yml):
//   - every text is in every folder of locales/, and fills in the same names there as in Japanese
//   - no translation is of a Japanese text changed since (locales/<tag>/translated-from.txt)
//   - a language whose glossary lists the words it has (locales/<tag>/glossary.md) is written in those alone
//   - every text is asked for in src/, crates/core/src/, crates/primitives/src/, crates/protocol/src/ or crates/ui-kit/src/, and
//     every one asked for is there
//   - no Japanese is written in them, but in the tests and in what no screen shows (not_shown! of crates/core/src/i18n.rs)
//
//   node scripts/check-translations.ts [--still-fits <id>]...
//   node scripts/check-translations.ts --locked
//
// Without --locked it first writes what it can by itself: which Japanese each new or changed translation is of. A
// translation left as it was while its Japanese changed is not written, but reported, until it is changed, or said to fit
// the new text as it is with --still-fits. With --locked, as in CI, it writes nothing, and reports what it would have
// written.
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { parseArgs } from "node:util";
import { ROOT } from "./native.ts";

/** The language the texts are written in, and the others translated from. */
const SOURCE = "ja";
/** gasho-gpui-core's sources, and the file of them that builds the texts in. */
const CORE = "crates/core/src/";
const BUILT_IN = `${CORE}i18n.rs`;
const PRIMITIVES = "crates/primitives/src/";
const PROTOCOL = "crates/protocol/src/";
const UI_KIT = "crates/ui-kit/src/";
const RECORD = "translated-from.txt";
const GLOSSARY = "glossary.md";
const RUN = "node scripts/check-translations.ts";

const RECORD_HEADER = `# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

# Which Japanese each text here was translated from: its id, and the hashes of the Japanese and of the translation.
# Written by ${RUN}, not by hand.
`;

const JAPANESE = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\u3000-\u303f\u30fb\u30fc\uff01-\uff60]/u;

/**
 * The macros whose texts are on no screen: what goes to stderr, a language's name in itself, and what is said to be on
 * none (the last two of crates/core/src/i18n.rs).
 */
const NOT_SHOWN = new Set(["eprintln", "language", "not_shown"]);

/** A text of a .ftl file. */
interface Text {
  file: string;
  line: number;
  source: string;
  /** The names it fills in, in the form for any number where it has several. */
  shown: Set<string>;
  /** Every name in it, those a form is chosen by too. */
  named: Set<string>;
}

type Names = Pick<Text, "shown" | "named">;

/**
 * The texts of a .ftl file by their ids, in order. Of Fluent it reads what Language of crates/core/src/i18n.rs shows: `{ $name }`,
 * `{ "text" }`, and the forms of `{ $name -> [one] … *[other] … }`; anything else is an error.
 */
function readFtl(file: string, source: string): [string, Text][] {
  let at = 0;
  const take = (pattern: RegExp): string | null => {
    pattern.lastIndex = at;
    const found = pattern.exec(source)?.[0] ?? null;
    at += found?.length ?? 0;
    return found;
  };
  const line = () => source.slice(0, at).split("\n").length;
  const fail = (expected: string): never => {
    throw new Error(`${file}:${line()}: cannot be read: ${expected}`);
  };

  const placeable = (names: Names): void => {
    take(/\{\s*/y);
    const name = take(/\$[a-zA-Z][\w-]*/y);
    if (name === null) {
      if (take(/"(?:[^"\\\n]|\\.)*"|-?\d+(?:\.\d+)?/y) === null) fail('only { $name }, { "text" } and { $name -> … } are read in braces');
    } else {
      names.named.add(name);
      if (take(/\s*->[ ]*\n/y) === null) names.shown.add(name);
      else forms(names);
    }
    if (take(/\s*\}/y) === null) fail("} is missing");
  };

  const forms = (names: Names): void => {
    let any = 0;
    for (let key; (key = take(/\s*\*?\[\s*[\w.-]+\s*\][ ]*/y)) !== null; ) {
      const form = pattern();
      for (const name of form.named) names.named.add(name);
      if (!key.trimStart().startsWith("*")) continue;
      any++;
      for (const name of form.shown) names.shown.add(name);
    }
    if (any !== 1) fail("one of the forms, and only one, is for any other number: *[other]");
  };

  /** Up to the line that is not of it: one that is not indented, or that starts a form, or ends them. */
  const pattern = (): Names => {
    const names = { shown: new Set<string>(), named: new Set<string>() };
    const start = at;
    for (;;) {
      if (source[at] === "{") placeable(names);
      else if (take(/[^{}\n]+|\n\s*(?=\{)|\n(?:[ ]*\n)*[ ]+(?=[^\s[*.}])/y) === null) break;
    }
    if (source.slice(start, at).trim() === "") fail("a text is missing");
    if (source[at] === "}") fail("} without a {");
    return names;
  };

  const texts: [string, Text][] = [];
  for (;;) {
    take(/(?:[ ]*(?:\n|$)|#[^\n]*(?:\n|$))*/y);
    if (at >= source.length) return texts;
    const from = line();
    const id = take(/[a-zA-Z][\w-]*(?=[ ]*=)/y) ?? fail("a line is a comment (#), or a text (id = text) and the indented lines after it");
    take(/[ ]*=[ ]*/y);
    const start = at;
    const names = pattern();
    const lines = source.slice(start, at).split("\n");
    texts.push([id, { file, line: from, source: lines.map((l) => l.trim()).join("\n").trim(), ...names }]);
  }
}

interface Token {
  kind: "name" | "text" | "mark";
  value: string;
  line: number;
}

const TOKEN =
  /((?:\s+|\/\/[^\n]*|[=<>&*+\-?]+)+)|(\/\*)|[bc]?r(#*)"([\s\S]*?)"\3|[bc]?"((?:[^"\\]+|\\[\s\S])*)"|b?'(\\(?:u\{[^}]*\}|x..|[\s\S])|[^\\'])'|('\w+)|([\p{L}\p{N}_]+)|([\s\S])/uy;

/** Rust's source in tokens, without its comments, its lifetimes and most of its operators. */
function readRust(source: string): Token[] {
  const tokens: Token[] = [];
  let line = 1;
  let newline = source.indexOf("\n");
  TOKEN.lastIndex = 0;
  for (let found; (found = TOKEN.exec(source)) !== null; ) {
    const [, skipped, block, , raw, text = raw, char = text, lifetime, name, mark] = found;
    if (skipped !== undefined || lifetime !== undefined) continue;
    if (block !== undefined) {
      // One comment may be inside another.
      const edges = /\/\*|\*\/|$/g;
      edges.lastIndex = TOKEN.lastIndex;
      for (let depth = 1, edge; depth > 0 && (edge = edges.exec(source))![0] !== ""; ) depth += edge![0] === "/*" ? 1 : -1;
      TOKEN.lastIndex = edges.lastIndex;
      continue;
    }
    for (; newline !== -1 && newline < found.index; newline = source.indexOf("\n", newline + 1)) line++;
    if (char !== undefined) tokens.push({ kind: "text", value: char, line });
    else if (name !== undefined) tokens.push({ kind: "name", value: name, line });
    else tokens.push({ kind: "mark", value: mark, line });
  }
  return tokens;
}

const is = (token: Token | undefined, mark: string): boolean => token?.kind === "mark" && token.value === mark;

/** Where the bracket at `open` closes. */
function close(tokens: Token[], open: number): number {
  let depth = 0;
  for (let i = open; i < tokens.length; i++) {
    if (tokens[i].kind !== "mark") continue;
    if ("([{".includes(tokens[i].value)) depth++;
    else if (")]}".includes(tokens[i].value) && --depth === 0) return i;
  }
  return tokens.length;
}

/** What of `tokens`, those of `file`, is in the app: not its tests, whose modules in files of their own are in `tests`. */
function withoutTests(file: string, tokens: Token[]): { app: Token[]; tests: string[] } {
  const app: Token[] = [];
  const tests: string[] = [];
  /** The modules written out in `file` that `i` is in, whose own files are in folders of their names. */
  const inline: { name: string; end: number }[] = [];
  const attribute = (i: number) => (is(tokens[i], "#") && is(tokens[i + 1], "[") ? close(tokens, i + 1) : null);
  for (let i = 0; i < tokens.length; i++) {
    while (inline.length > 0 && inline.at(-1)!.end <= i) inline.pop();
    if (tokens[i].value === "mod" && tokens[i].kind === "name" && is(tokens[i + 2], "{")) inline.push({ name: tokens[i + 1].value, end: close(tokens, i + 2) });
    let end = attribute(i);
    const said = end === null ? "" : tokens.slice(i + 2, end).map((token) => token.value).join(" ");
    if (end === null || !/^(?:test$|cfg \( (?:test \)|all \( test ,))/.test(said)) {
      app.push(tokens[i]);
      continue;
    }
    let at: string | undefined;
    for (let next; (next = attribute(end + 1)) !== null; end = next) {
      if (tokens[end + 3].value === "path") at = tokens[end + 4].value;
    }
    const item = end + 1;
    for (i = item; i < tokens.length && !is(tokens[i], ";") && !is(tokens[i], ",") && !is(tokens[i], "{"); i++) {
      if (is(tokens[i], "(") || is(tokens[i], "[")) i = close(tokens, i);
    }
    if (is(tokens[i], "{")) i = close(tokens, i);
    else if (tokens[i - 2]?.value === "mod" && is(tokens[i], ";")) {
      const inside = /(?:^|\/)(?:mod|lib|main)\.rs$/.test(file) ? path.posix.dirname(file) : file.slice(0, -".rs".length);
      tests.push(at === undefined ? path.posix.join(inside, ...inline.map((module) => module.name), tokens[i - 1].value) : path.posix.join(path.posix.dirname(file), at));
    }
  }
  return { app, tests };
}

/** The Japanese the screens may show that is written in `app`. */
function japanese(app: Token[]): Token[] {
  const found: Token[] = [];
  for (let i = 0; i < app.length; i++) {
    if (app[i].kind === "name" && NOT_SHOWN.has(app[i].value) && is(app[i + 1], "!")) i = close(app, i + 2);
    else if (app[i].kind === "text" && JAPANESE.test(app[i].value)) found.push(app[i]);
  }
  return found;
}

const hash = (text: string): string => createHash("sha256").update(text).digest("hex").slice(0, 8);

const listOf = (text: string): string[] => text.split("\n").filter((line) => line !== "" && !line.startsWith("#"));

const slashes = (file: string): string => file.replaceAll(path.sep, "/");

const read = (root: string, file: string): string => {
  const full = path.join(root, file);
  return fs.existsSync(full) ? fs.readFileSync(full, "utf8").replaceAll("\r\n", "\n") : "";
};

const at = (text: Text): string => `${text.file}:${text.line}`;

const quoted = (text: string): string => `"${text.replace(/\s+/g, " ")}"`;

/** The words in `text`, and the names in Latin letters where it is Japanese. */
const wordsIn = (text: string): string[] => text.match(/\p{Script=Latin}+|\p{L}+/gu) ?? [];

/** The words and the names the glossary of the language `tag` lists, for one that is written in those alone. */
function listed(root: string, tag: string): Set<string> | null {
  const lists = read(root, `locales/${tag}/${GLOSSARY}`)
    .split(/^## /m)
    .filter((section) => /^(?:単語|名前)\n/.test(section));
  if (lists.length === 0) return null;
  return new Set(lists.flatMap((list) => [...list.matchAll(/`([^`]+)`/g)].flatMap(([, words]) => wordsIn(words))));
}

/** The texts of each folder of `locales/`, by their ids, and what is wrong with their files. */
export function textsOf(root: string): { languages: Map<string, Map<string, Text>>; problems: string[] } {
  const languages = new Map<string, Map<string, Text>>();
  const problems: string[] = [];
  for (const tag of fs.readdirSync(path.join(root, "locales")).sort()) {
    if (!fs.statSync(path.join(root, "locales", tag)).isDirectory()) continue;
    const own = new Map<string, Text>();
    languages.set(tag, own);
    for (const file of fs.globSync(`locales/${tag}/*.ftl`, { cwd: root }).map(slashes).sort()) {
      try {
        for (const [id, text] of readFtl(file, read(root, file))) {
          const other = own.get(id);
          if (other) problems.push(`${id} is twice in locales/${tag}/: ${at(other)} and ${at(text)}`);
          own.set(id, text);
        }
      } catch (e) {
        problems.push((e as Error).message);
      }
    }
  }
  return { languages, problems };
}

/** What each file of `src/`, `crates/core/src/`, `crates/primitives/src/`, `crates/protocol/src/` and `crates/ui-kit/src/` puts in the app. */
function sourcesOf(root: string): Map<string, Token[]> {
  const sources = new Map<string, Token[]>();
  const modules: string[] = [];
  for (const file of fs.globSync(["src/**/*.rs", `${CORE}**/*.rs`, `${PRIMITIVES}**/*.rs`, `${PROTOCOL}**/*.rs`, `${UI_KIT}**/*.rs`], { cwd: root }).map(slashes).sort()) {
    const { app, tests } = withoutTests(file, readRust(read(root, file)));
    sources.set(file, app);
    modules.push(...tests);
  }
  for (const file of sources.keys()) {
    if (modules.some((module) => file === module || file === `${module}.rs` || file.startsWith(`${module}/`))) sources.delete(file);
  }
  return sources;
}

/** The ids the app asks for texts by, with where; and every string it could ask by, but those that name an element. */
function idsIn(sources: Map<string, Token[]>, tags: Iterable<string>): { asked: Map<string, string>; strings: Set<string> } {
  // Put together from the tag in Language::name_in.
  const asked = new Map([...tags].map((tag) => [`language-name-${tag}`, BUILT_IN]));
  const strings = new Set(asked.keys());
  for (const [file, app] of sources) {
    app.forEach((token, i) => {
      if (token.kind !== "text") return;
      const before = app.slice(Math.max(0, i - 5), i).map((t) => t.value).join("");
      if (/\.(?:id|debug_selector)\((?:\|\|)?$/.test(before)) return;
      strings.add(token.value);
      if (/^i18n::(?:text(?:_with)?|around|list)\($/.test(before)) asked.set(token.value, `${file}:${token.line}`);
    });
  }
  return { asked, strings };
}

export interface Options {
  locked?: boolean;
  stillFits?: string[];
}

/** What is wrong with the texts of the app in `root`, one line for each, and the files written. */
export function check(root: string, { locked = false, stillFits = [] }: Options = {}): { problems: string[]; written: string[] } {
  const written: string[] = [];
  const { languages, problems } = textsOf(root);
  // The rest would be about the texts that could not be read.
  if (problems.length > 0) return { problems, written };
  const keep = (file: string, text: string): void => {
    if (read(root, file) === text) return;
    if (locked) problems.push(`${file} is out of date: run \`${RUN}\`, and commit what it writes`);
    else {
      fs.writeFileSync(path.join(root, file), text);
      written.push(file);
    }
  };
  const sources = sourcesOf(root);
  const source = languages.get(SOURCE) ?? new Map<string, Text>();

  // Every text the app asks for is in every language, and no other.
  const { asked, strings } = idsIn(sources, languages.keys());
  for (const id of new Set([...source.keys(), ...[...languages.values()].flatMap((own) => [...own.keys()]), ...asked.keys()])) {
    const without = [...languages].filter(([, own]) => !own.has(id)).map(([tag]) => `locales/${tag}/`);
    const text = source.get(id) ?? [...languages.values()].map((own) => own.get(id)).find((own) => own !== undefined);
    if (without.length > 0) {
      problems.push(`${id} is not in ${without.join(", ")}: add it there (${text ? `in ${at(text)} it is ${quoted(text.source)}` : `${asked.get(id)} asks for it`})`);
    }
    if (text && !strings.has(id)) problems.push(`${id} is asked for nowhere in src/, ${CORE}, ${PRIMITIVES}, ${PROTOCOL} or ${UI_KIT}: delete it from every language (${at(text)})`);
  }
  const built = read(root, BUILT_IN);
  for (const name of new Set([...languages.values()].flatMap((own) => [...own.values()].map((text) => path.posix.basename(text.file))))) {
    if (!built.includes(`/${name}"`)) problems.push(`locales/*/${name} is not built into the app: add it to language! in ${BUILT_IN}`);
  }

  // Each translation fills in the names the Japanese does, is of the Japanese there is now, and has only the words its
  // language is to be written in.
  const old = new Map<string, Text[]>();
  for (const [tag, own] of languages) {
    if (tag === SOURCE) continue;
    const record = `locales/${tag}/${RECORD}`;
    const lines = new Map(listOf(read(root, record)).map((line) => [line.split(" ")[0], line]));
    const now: string[] = [];
    const words = listed(root, tag);
    for (const [id, text] of own) {
      const from = source.get(id);
      if (!from) continue;
      if (words) {
        const names = new Set(wordsIn(from.source));
        // Not the names it fills in, the forms by a number, nor what is quoted for Fluent's sake.
        const said = text.source.replace(/\$[\w-]+|\*?\[[\w.-]+\]|\{\s*"[^"]*"\s*\}/g, " ");
        const others = [...new Set(wordsIn(said))].filter((word) => !words.has(word) && !names.has(word));
        if (others.length > 0) {
          problems.push(`${id} says ${others.join(", ")} in ${at(text)}, which neither locales/${tag}/${GLOSSARY} lists nor the Japanese says: ${quoted(from.source)}`);
        }
      }
      const lost = [...from.named].filter((name) => !text.named.has(name) || (from.shown.has(name) && !text.shown.has(name)));
      if (lost.length > 0) problems.push(`${id} leaves out ${lost.join(", ")} in ${at(text)}, which the Japanese fills in: ${quoted(from.source)}`);
      const unknown = [...text.named].filter((name) => !from.named.has(name));
      if (unknown.length > 0) problems.push(`${id} fills in ${unknown.join(", ")} in ${at(text)}, which the Japanese does not have: ${quoted(from.source)}`);

      const line = lines.get(id);
      const [, fromThen, then] = line?.split(" ") ?? [];
      if (line && then === hash(text.source) && fromThen !== hash(from.source) && !stillFits.includes(id)) {
        old.set(id, [...(old.get(id) ?? []), text]);
        now.push(line);
      } else now.push(`${id} ${hash(from.source)} ${hash(text.source)}`);
    }
    keep(record, `${RECORD_HEADER}${now.sort().map((line) => `${line}\n`).join("")}`);
  }
  for (const [id, translations] of old) {
    problems.push(
      `${id} is now ${quoted(source.get(id)!.source)} in Japanese, and ${translations.map(at).join(", ")} was translated from what it was before: ` +
        `translate it again, or, if it fits the new text as it is, run \`${RUN} --still-fits ${id}\``,
    );
  }

  // A space between a currency sign `$` and a placeholder must be a no-break space (U+00A0).
  const PLAIN_SPACE_BY_DOLLAR =
    /\{\s*\$[a-zA-Z0-9_-]+\s*\}(?: +|\{\s*" +"\s*\})\$(?![0-9{])|\$(?: +|\{\s*" +"\s*\})\{\s*\$[a-zA-Z0-9_-]+\s*\}/;
  for (const [, own] of languages) {
    for (const [id, text] of own) {
      if (PLAIN_SPACE_BY_DOLLAR.test(text.source)) {
        problems.push(
          `${id} has a plain space between a number placeholder and "$" in ${at(text)}: use a no-break space (U+00A0) instead`,
        );
      }
    }
  }

  // No Japanese is in the source.
  for (const [file, app] of sources) {
    for (const { value, line } of japanese(app)) {
      problems.push(
        `${file}:${line}: ${quoted(value)} is written in the source: put it in every language of locales/, first in locales/${SOURCE}/, and ask for it by its id (${BUILT_IN}); ` +
          `or, where no screen shows it, put it in not_shown!`,
      );
    }
  }

  return { problems, written };
}

function main(): void {
  const { values } = parseArgs({
    options: { locked: { type: "boolean" }, "still-fits": { type: "string", multiple: true } },
  });
  const { problems, written } = check(ROOT, { locked: values.locked, stillFits: values["still-fits"] });
  for (const file of written) console.log(`wrote ${file}: commit it with the change`);
  if (problems.length > 0) {
    for (const p of problems) console.error(`✗ ${p}`);
    console.error("\nHow texts are added, changed and translated: .agents/skills/translate-texts/SKILL.md");
    process.exit(1);
  }
  console.log("✓ every text is in every language");
}

if (import.meta.main) main();
