// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Claude's text in a card of its reply, as gasho-web's card reads it: the parser of
//! `components/ui/ai-response.tsx` (`parseMarkdown`, line by line, and `INLINE` within a line), not CommonMark's. Its
//! regular expressions are followed here by hand, their backtracking and look-arounds included. Raw HTML stays as the
//! text it is typed as, and character references (`&amp;`) are not decoded.

use super::{Alignment, Block, Inline, List, ListItem, Table, js_space, push_text};

/// `text` as gasho-web's card reads it (`parseMarkdown`).
pub fn parse(text: &str) -> Vec<Block> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    parse_lines(&lines)
}

/// What ends a line for JavaScript's `.`, which matches anything else.
fn line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// JavaScript's `\w`.
fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn trim(text: &str) -> &str {
    text.trim_matches(js_space)
}

/// How many characters of white space a line begins with (`indentOf`).
fn indent_of(line: &str) -> usize {
    line.chars().take_while(|&c| js_space(c)).count()
}

/// The line without its first `n` characters.
fn after_chars(line: &str, n: usize) -> &str {
    line.char_indices().nth(n).map_or("", |(at, _)| &line[at..])
}

/// After at most three spaces (` {0,3}`): what follows them, unless a fourth space does.
fn after_three_spaces(line: &str) -> Option<&str> {
    let rest = line.trim_start_matches(' ');
    (line.len() - rest.len() <= 3).then_some(rest)
}

/// A fence that opens a code block (`RE.fence`): its character, how many of them, and the language after it.
struct Fence {
    mark: char,
    len: usize,
    lang: String,
}

fn fence(line: &str) -> Option<Fence> {
    let rest = after_three_spaces(line)?;
    let mark = rest.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let after = rest.trim_start_matches(mark);
    let len = rest.len() - after.len();
    if len < 3 || after.contains('`') {
        return None;
    }
    let lang: String = after
        .trim_start_matches(js_space)
        .chars()
        .take_while(|&c| !js_space(c))
        .collect();
    Some(Fence {
        mark,
        len,
        lang: if lang.is_empty() { "text".to_owned() } else { lang },
    })
}

/// Whether a line closes a code block opened by `fence`: its character, at least as many of them.
fn closes(line: &str, fence: &Fence) -> bool {
    let line = trim(line);
    line.chars().count() >= fence.len && line.chars().all(|c| c == fence.mark)
}

/// A heading (`RE.heading`): its level and its text, without the marks that close it.
fn heading(line: &str) -> Option<(u8, String)> {
    let rest = after_three_spaces(line)?;
    let after = rest.trim_start_matches('#');
    let level = rest.len() - after.len();
    if !(1..=6).contains(&level) {
        return None;
    }
    let Some(first) = after.chars().next() else {
        return Some((level as u8, String::new()));
    };
    if !js_space(first) {
        return None;
    }
    let text = after.trim_start_matches(js_space);
    // The text is as short as it can be (`(.*?)`), before what closes the heading.
    let closing = |tail: &str| {
        let tail = tail.trim_end_matches(js_space);
        let hashes = tail.trim_end_matches('#');
        tail.is_empty() || (hashes.len() < tail.len() && !hashes.is_empty() && hashes.chars().all(js_space))
    };
    let ends = text.char_indices().map(|(at, _)| at).chain([text.len()]);
    for end in ends {
        if closing(&text[end..]) {
            return Some((level as u8, text[..end].to_owned()));
        }
        if text[end..].starts_with(line_end) {
            break;
        }
    }
    // The text cannot go past the end of a line, nor can the heading be without it.
    None
}

/// A thematic break (`RE.hr`): three or more of one of `-`, `*` and `_`, with nothing else but white space.
fn is_rule(line: &str) -> bool {
    let Some(rest) = after_three_spaces(line) else {
        return false;
    };
    let Some(mark) = rest.chars().next().filter(|c| matches!(c, '-' | '*' | '_')) else {
        return false;
    };
    rest.chars().all(|c| c == mark || js_space(c)) && rest.chars().filter(|&c| c == mark).count() >= 3
}

/// A list item's line (`RE.item`): its indent, its marker, and its text.
struct Item {
    indent: usize,
    marker_len: usize,
    /// An ordered list's item: its number.
    number: Option<u32>,
    text: String,
}

fn item(line: &str) -> Option<Item> {
    let indent = indent_of(line);
    let rest = after_chars(line, indent);
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    let (marker_len, number) = match rest.chars().next()? {
        '-' | '*' | '+' => (1, None),
        _ if (1..=9).contains(&digits) && matches!(rest[digits..].chars().next(), Some('.' | ')')) => {
            (digits + 1, rest[..digits].parse().ok())
        }
        _ => return None,
    };
    let after = &rest[marker_len..];
    let text = match after.chars().next() {
        None => "",
        Some(c) if js_space(c) => after.trim_start_matches(js_space),
        Some(_) => return None,
    };
    if text.contains(line_end) {
        return None;
    }
    Some(Item {
        indent,
        marker_len,
        number,
        text: text.to_owned(),
    })
}

/// A quote's line (`RE.quote`): what follows its `>`, and one space or tab after it.
fn quote(line: &str) -> Option<&str> {
    let rest = after_three_spaces(line)?.strip_prefix('>')?;
    let rest = match rest.chars().next() {
        Some(c) if js_space(c) => &rest[c.len_utf8()..],
        _ => rest,
    };
    (!rest.contains(line_end)).then_some(rest)
}

/// A task's box at the start of an item's text (`RE.task`): whether it is checked, and the text after it.
fn task(text: &str) -> Option<(bool, &str)> {
    let rest = text.strip_prefix('[')?;
    let checked = match rest.chars().next()? {
        ' ' => false,
        'x' | 'X' => true,
        _ => return None,
    };
    let after = rest[1..].strip_prefix(']')?;
    after
        .starts_with(js_space)
        .then(|| (checked, after.trim_start_matches(js_space)))
}

/// A table's delimiter row (`RE.tableDiv`): `:---`, `---:` or `:---:` cells between pipes.
fn is_delimiter_row(line: &str) -> bool {
    let line = trim(line);
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = line.strip_suffix('|').unwrap_or(line);
    line.split('|').all(|cell| {
        let cell = trim(cell);
        let cell = cell.strip_prefix(':').unwrap_or(cell);
        let cell = cell.strip_suffix(':').unwrap_or(cell);
        !cell.is_empty() && cell.chars().all(|c| c == '-')
    })
}

fn is_table(lines: &[String], i: usize) -> bool {
    lines[i].contains('|')
        && lines
            .get(i + 1)
            .is_some_and(|next| is_delimiter_row(next) && next.contains('-'))
}

/// The cells of a table's row: split at a `|` that is neither escaped (`\|`) nor in `code` (`splitRow`).
fn split_row(line: &str) -> Vec<String> {
    let line = trim(line);
    let line = line.strip_prefix('|').unwrap_or(line);
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut code = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push('|');
                chars.next();
            }
            '`' => {
                code = !code;
                cell.push(c);
            }
            '|' if !code => cells.push(trim(&std::mem::take(&mut cell)).to_owned()),
            _ => cell.push(c),
        }
    }
    if !trim(&cell).is_empty() || !line.ends_with('|') {
        cells.push(trim(&cell).to_owned());
    }
    cells
}

fn align_of(cell: &str) -> Option<Alignment> {
    let cell = trim(cell);
    match (cell.starts_with(':'), cell.ends_with(':')) {
        (true, true) => Some(Alignment::Center),
        (false, true) => Some(Alignment::Right),
        (true, false) => Some(Alignment::Left),
        (false, false) => None,
    }
}

/// Whether a line begins a block, ending a paragraph before it (`startsBlock`).
fn starts_block(lines: &[String], i: usize) -> bool {
    let line = &lines[i];
    fence(line).is_some()
        || heading(line).is_some()
        || is_rule(line)
        || item(line).is_some()
        || quote(line).is_some()
        || is_table(lines, i)
}

fn parse_lines(lines: &[String]) -> Vec<Block> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];

        if let Some(fence) = fence(line) {
            let indent = indent_of(line);
            let mut code = Vec::new();
            i += 1;
            // Closed by a fence of its character, at least as long; or by the end of the text.
            while i < lines.len() && !closes(&lines[i], &fence) {
                let l = &lines[i];
                code.push(after_chars(l, indent.min(indent_of(l))));
                i += 1;
            }
            let open = i == lines.len();
            i += 1;
            out.push(Block::CodeBlock {
                lang: fence.lang,
                code: code.join("\n"),
                open: Some(open),
            });
            continue;
        }

        if is_table(lines, i) {
            let head = split_row(line);
            let aligns: Vec<Option<Alignment>> = split_row(&lines[i + 1]).iter().map(|c| align_of(c)).collect();
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].contains('|') && !trim(&lines[i]).is_empty() {
                rows.push(split_row(&lines[i]));
                i += 1;
            }
            // A cell for each column: the missing ones empty, the ones past the last column left out.
            out.push(Block::Table(Table {
                aligns: (0..head.len()).map(|c| aligns.get(c).copied().flatten()).collect(),
                rows: rows
                    .iter()
                    .map(|row| {
                        (0..head.len())
                            .map(|c| inline(row.get(c).map_or("", String::as_str)))
                            .collect()
                    })
                    .collect(),
                head: head.iter().map(|h| inline(h)).collect(),
            }));
            continue;
        }

        if let Some((level, text)) = heading(line) {
            out.push(Block::Heading {
                level,
                spans: inline(&text),
            });
            i += 1;
            continue;
        }

        if is_rule(line) {
            out.push(Block::Rule);
            i += 1;
            continue;
        }

        if quote(line).is_some() {
            let mut quoted = Vec::new();
            // A line that follows without ">" goes on the quote's paragraph (a lazy continuation).
            while let Some(l) = lines.get(i) {
                let shown = match quote(l) {
                    Some(q) => q,
                    None if !quoted.is_empty() && !trim(l).is_empty() && !starts_block(lines, i) => l,
                    None => break,
                };
                quoted.push(shown.to_owned());
                i += 1;
            }
            out.push(Block::Quote(parse_lines(&quoted)));
            continue;
        }

        if let Some(first) = item(line) {
            i = list(lines, i, first, &mut out);
            continue;
        }

        if trim(line).is_empty() {
            i += 1;
            continue;
        }

        let mut paragraph = Vec::new();
        while i < lines.len() && !trim(&lines[i]).is_empty() && !(!paragraph.is_empty() && starts_block(lines, i)) {
            paragraph.push(trim(&lines[i]));
            i += 1;
        }
        out.push(Block::Paragraph(paragraph_spans(&paragraph)));
    }
    out
}

/// The list starting at line `i` with its `first` item, put in `out`: where the lines after it start.
fn list(lines: &[String], mut i: usize, first: Item, out: &mut Vec<Block>) -> usize {
    struct Lines {
        checked: Option<bool>,
        lines: Vec<String>,
    }
    let ordered = first.number.is_some();
    let base = first.indent;
    let mut items: Vec<Lines> = Vec::new();
    let mut content = base + first.marker_len + 1;
    while let Some(l) = lines.get(i) {
        let m = item(l);
        if let Some(m) = &m
            && m.indent < content
            && m.indent + 1 >= base
            && m.number.is_some() == ordered
            && m.indent <= base + 1
        {
            items.push(match task(&m.text) {
                Some((checked, text)) => Lines {
                    checked: Some(checked),
                    lines: vec![text.to_owned()],
                },
                None => Lines {
                    checked: None,
                    lines: vec![m.text.clone()],
                },
            });
            content = m.indent + m.marker_len + 1;
            i += 1;
            continue;
        }
        let Some(current) = items.last_mut() else {
            break;
        };
        if trim(l).is_empty() {
            // A blank line goes on only when what follows belongs to the list.
            let next = lines[i + 1..].iter().find(|l| !trim(l).is_empty());
            let goes_on = next.is_some_and(|next| {
                indent_of(next) >= content
                    || item(next).is_some_and(|n| n.indent <= base + 1 && n.number.is_some() == ordered)
            });
            if !goes_on {
                break;
            }
            current.lines.push(String::new());
            i += 1;
            continue;
        }
        let indent = indent_of(l);
        if indent >= content || (indent > base && m.is_some()) {
            // A nested block (a list, code): its indent taken off.
            current.lines.push(after_chars(l, content.min(indent)).to_owned());
            i += 1;
            continue;
        }
        // A lazy continuation of the item's paragraph.
        if current.lines.last().is_some_and(|last| !trim(last).is_empty()) && !starts_block(lines, i) {
            current.lines.push(trim(l).to_owned());
            i += 1;
            continue;
        }
        break;
    }
    out.push(Block::List(List {
        ordered,
        start: first.number.unwrap_or(1),
        loose: false,
        items: items
            .into_iter()
            .map(|item| ListItem {
                checked: item.checked,
                mark: None,
                blocks: parse_lines(&item.lines),
            })
            .collect(),
    }));
    i
}

/// A paragraph's lines, each newline a line break (as remark-breaks makes it).
fn paragraph_spans(lines: &[&str]) -> Vec<Inline> {
    let mut spans = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        if n > 0 {
            spans.push(Inline::Break);
        }
        inline_into(&line.chars().collect::<Vec<_>>(), &mut spans);
    }
    spans
}

/// What a line holds (`renderInline`).
fn inline(text: &str) -> Vec<Inline> {
    let mut spans = Vec::new();
    inline_into(&text.chars().collect::<Vec<_>>(), &mut spans);
    spans
}

fn text_of(chars: &[char]) -> String {
    chars.iter().collect()
}

fn inline_into(t: &[char], spans: &mut Vec<Inline>) {
    let mut last = 0;
    let mut i = 0;
    while i < t.len() {
        let Some((end, span)) = span_at(t, i) else {
            i += 1;
            continue;
        };
        push_text(spans, &text_of(&t[last..i]));
        match span {
            Span::Text(text) => push_text(spans, &text),
            Span::Inline(span) => spans.push(span),
        }
        last = end;
        i = end;
    }
    push_text(spans, &text_of(&t[last..]));
}

enum Span {
    Text(String),
    Inline(Inline),
}

/// What `INLINE` matches at `i`, its alternatives in order: where it ends, and what it is.
fn span_at(t: &[char], i: usize) -> Option<(usize, Span)> {
    let at = |k: usize| t.get(k).copied();
    let space = |k: usize| at(k).is_some_and(js_space);
    let word_at = |k: usize| at(k).is_some_and(word);
    let word_before = i.checked_sub(1).is_some_and(word_at);
    match t[i] {
        // An escaped character.
        '\\' if at(i + 1).is_some_and(|c| c.is_ascii_punctuation()) => {
            return Some((i + 2, Span::Text(t[i + 1].to_string())));
        }
        // `code`, ``co`de``.
        '`' => {
            if let Some((end, code)) = code_span(t, i) {
                return Some((end, Span::Inline(Inline::Code(code))));
            }
        }
        '!' if at(i + 1) == Some('[') => {
            if let Some((end, alt, url)) = link(t, i + 1, true) {
                let alt = text_of(alt);
                return Some((end, Span::Inline(Inline::Image { alt, url })));
            }
        }
        _ => {}
    }
    if t[i] == '['
        && let Some((end, label, url)) = link(t, i, false)
    {
        return Some((
            end,
            Span::Inline(Inline::Link {
                label: inline(&text_of(label)),
                url,
            }),
        ));
    }
    if t[i] == '<' {
        let rest = &t[i + 1..];
        let scheme = ["https://", "http://", "mailto:"]
            .into_iter()
            .find(|s| rest.len() >= s.chars().count() && rest.iter().zip(s.chars()).all(|(a, b)| *a == b));
        if let Some(scheme) = scheme {
            let from = i + 1 + scheme.len();
            let end = (from..t.len())
                .find(|&k| t[k] == '>' || js_space(t[k]))
                .unwrap_or(t.len());
            if end > from && at(end) == Some('>') {
                let href = text_of(&t[i + 1..end]);
                return Some((end + 1, Span::Inline(link_to(href))));
            }
        }
    }
    if t[i] == 'h' {
        let rest = text_of(&t[i..t.len().min(i + 8)]);
        let scheme = ["https://", "http://"].into_iter().find(|s| rest.starts_with(s));
        if let Some(scheme) = scheme {
            // As far as it goes, but for what ends a sentence after it.
            let from = i + scheme.len();
            let run = (from..t.len())
                .find(|&k| js_space(t[k]) || t[k] == '<')
                .unwrap_or(t.len());
            let trailing = |c: char| js_space(c) || "<.,:;\"')]!?*_~".contains(c);
            if let Some(last) = (from..run).rev().find(|&k| !trailing(t[k])) {
                return Some((last + 1, Span::Inline(link_to(text_of(&t[i..=last])))));
            }
        }
    }
    // **strong**, __strong__ and ~~strikethrough~~: their content starts and ends with something not a space.
    let paired = |mark: char, edges: bool| -> Option<usize> {
        if at(i) != Some(mark) || at(i + 1) != Some(mark) || !at(i + 2).is_some_and(|c| !js_space(c)) {
            return None;
        }
        if edges && word_before {
            return None;
        }
        (i + 2..t.len())
            .find(|&k| !space(k) && at(k + 1) == Some(mark) && at(k + 2) == Some(mark) && !(edges && word_at(k + 3)))
    };
    if let Some(k) = paired('*', false).or_else(|| paired('_', true)) {
        return Some((k + 3, Span::Inline(Inline::Strong(inline(&text_of(&t[i + 2..=k]))))));
    }
    if let Some(k) = paired('~', false) {
        return Some((k + 3, Span::Inline(Inline::Strike(inline(&text_of(&t[i + 2..=k]))))));
    }
    // *em* and _em_: their content has no mark of theirs, and starts and ends with something not a space.
    let single = |mark: char, edges: bool| -> Option<usize> {
        let next = at(i + 1)?;
        if t[i] != mark || js_space(next) || next == mark || (edges && word_before) {
            return None;
        }
        let close = (i + 1..t.len()).find(|&k| t[k] == mark)?;
        (!space(close - 1) && !(edges && word_at(close + 1))).then_some(close)
    };
    if let Some(close) = single('*', false).or_else(|| single('_', true)) {
        return Some((
            close + 1,
            Span::Inline(Inline::Emphasis(inline(&text_of(&t[i + 1..close])))),
        ));
    }
    None
}

fn link_to(href: String) -> Inline {
    Inline::Link {
        label: vec![Inline::Text(href.clone())],
        url: href,
    }
}

/// A code span at `i`: where it ends, and its code. A run of backticks closes it only when it is as long as the one that
/// opens it, and not right after its first character while another run does; the space at each end of code that starts
/// and ends with one is taken off.
fn code_span(t: &[char], i: usize) -> Option<(usize, String)> {
    let ticks = t[i..].iter().take_while(|&&c| c == '`').count();
    let first = i + ticks;
    if t.get(first).is_none_or(|&c| c == '\n') {
        return None;
    }
    let run_at = |p: usize| {
        t[p - 1] != '`'
            && t.len() >= p + ticks
            && t[p..p + ticks].iter().all(|&c| c == '`')
            && t.get(p + ticks) != Some(&'`')
    };
    // `(?:[\s\S]*?[^\x60])?` is tried before it is left out: code longer than its first character closes first, at the
    // nearest run; only without one does a run right after that character close it.
    let close = (first + 2..=t.len().saturating_sub(ticks))
        .find(|&p| run_at(p))
        .or_else(|| (first + 1 + ticks <= t.len() && run_at(first + 1)).then_some(first + 1))?;
    let inner = &t[first..close];
    let padded = inner.len() >= 2
        && inner[0] == ' '
        && inner[inner.len() - 1] == ' '
        && !inner.iter().any(|&c| line_end(c))
        && inner.iter().any(|&c| !js_space(c));
    let inner = if padded { &inner[1..inner.len() - 1] } else { inner };
    Some((close + ticks, text_of(inner)))
}

/// A link (or with `image`, an image after its `!`) at `i`: where it ends, its label, and where it goes. The label has no
/// `]` (an image's may be empty); the address has neither white space nor parentheses but for a pair of them, and a
/// title in quotes after it is left out.
fn link(t: &[char], i: usize, image: bool) -> Option<(usize, &[char], String)> {
    let close = (i + 1..t.len()).find(|&k| t[k] == ']' || t[k] == '\n')?;
    if t[close] != ']' || (!image && close == i + 1) || t.get(close + 1) != Some(&'(') {
        return None;
    }
    let plain = |c: char| !matches!(c, '(' | ')') && !js_space(c);
    let mut k = close + 2;
    loop {
        match t.get(k) {
            Some(&c) if plain(c) => k += 1,
            Some('(') => {
                let inner = t[k + 1..].iter().take_while(|&&c| plain(c)).count();
                if t.get(k + 1 + inner) != Some(&')') {
                    break;
                }
                k += inner + 2;
            }
            _ => break,
        }
    }
    let url = text_of(&t[close + 2..k]);
    let label = &t[i + 1..close];
    if t.get(k) == Some(&')') {
        return Some((k + 1, label, url));
    }
    // `"title"` after white space.
    let quote = (k..t.len())
        .find(|&q| !js_space(t[q]))
        .filter(|&q| q > k && t[q] == '"')?;
    let end = (quote + 1..t.len()).find(|&q| t[q] == '"')?;
    (t.get(end + 1) == Some(&')')).then_some((end + 2, label, url))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Inline {
        Inline::Text(s.to_owned())
    }

    fn link(label: &str, url: &str) -> Inline {
        Inline::Link {
            label: vec![text(label)],
            url: url.to_owned(),
        }
    }

    fn para(spans: Vec<Inline>) -> Block {
        Block::Paragraph(spans)
    }

    fn item(checked: Option<bool>, blocks: Vec<Block>) -> ListItem {
        ListItem {
            checked,
            mark: None,
            blocks,
        }
    }

    fn list(ordered: bool, start: u32, items: Vec<ListItem>) -> Block {
        Block::List(List {
            ordered,
            start,
            loose: false,
            items,
        })
    }

    // gasho-web's test/ai-response.test.tsx: what react-markdown with GitHub's extensions drew.
    #[test]
    fn tables_task_lists_nested_lists_code_quotes_and_line_breaks_are_read_as_gasho_web_s_card_reads_them() {
        let source = [
            "# 見出し",
            "1 行目",
            "2 行目",
            "",
            "| 名前 | 数 |",
            "| :--- | ---: |",
            "| `a\\|b` | 3 |",
            "",
            "- [x] 済んだこと",
            "- [ ] まだのこと",
            "",
            "3. 三つめ",
            "4. 四つめ",
            "   - 入れ子",
            "",
            "```ts",
            "const a = 1;",
            "```",
            "",
            "> 引用の **太字**",
            "",
            "~~取り消し~~ と _強調_ と snake_case_name と \\*そのまま\\*",
        ]
        .join("\n");
        assert_eq!(
            parse(&source),
            vec![
                Block::Heading {
                    level: 1,
                    spans: vec![text("見出し")],
                },
                para(vec![text("1 行目"), Inline::Break, text("2 行目")]),
                Block::Table(Table {
                    aligns: vec![Some(Alignment::Left), Some(Alignment::Right)],
                    head: vec![vec![text("名前")], vec![text("数")]],
                    rows: vec![vec![vec![Inline::Code("a|b".to_owned())], vec![text("3")]]],
                }),
                list(
                    false,
                    1,
                    vec![
                        item(Some(true), vec![para(vec![text("済んだこと")])]),
                        item(Some(false), vec![para(vec![text("まだのこと")])]),
                    ],
                ),
                list(
                    true,
                    3,
                    vec![
                        item(None, vec![para(vec![text("三つめ")])]),
                        item(
                            None,
                            vec![
                                para(vec![text("四つめ")]),
                                list(false, 1, vec![item(None, vec![para(vec![text("入れ子")])])]),
                            ],
                        ),
                    ],
                ),
                Block::CodeBlock {
                    lang: "ts".to_owned(),
                    code: "const a = 1;".to_owned(),
                    open: Some(false),
                },
                Block::Quote(vec![para(vec![text("引用の "), Inline::Strong(vec![text("太字")])])]),
                para(vec![
                    Inline::Strike(vec![text("取り消し")]),
                    text(" と "),
                    Inline::Emphasis(vec![text("強調")]),
                    text(" と snake_case_name と *そのまま*"),
                ]),
            ]
        );
    }

    // gasho-web's test/ai-response.test.tsx: a link is kept whatever it opens (the screen tells the safe ones), an image
    // is one to it, and raw HTML and character references are the text they are typed as.
    #[test]
    fn links_autolinks_bare_addresses_images_raw_html_and_references_are_read_as_gasho_web_s_card_reads_them() {
        let source = [
            "[危ない](javascript:alert(1)) と [安全](https://example.com/a) と https://example.com/bare と <https://example.com/angle>",
            "",
            "![図](https://example.com/x.png)",
            "",
            "<img src=\"https://example.com/y.png\" onerror=\"alert(1)\"> <script>alert(1)</script> &amp;",
        ]
        .join("\n");
        assert_eq!(
            parse(&source),
            vec![
                para(vec![
                    link("危ない", "javascript:alert(1)"),
                    text(" と "),
                    link("安全", "https://example.com/a"),
                    text(" と "),
                    link("https://example.com/bare", "https://example.com/bare"),
                    text(" と "),
                    link("https://example.com/angle", "https://example.com/angle"),
                ]),
                para(vec![Inline::Image {
                    alt: "図".to_owned(),
                    url: "https://example.com/x.png".to_owned(),
                }]),
                // The address in the tag is a bare one, which INLINE finds as it finds any.
                para(vec![
                    text("<img src=\""),
                    link("https://example.com/y.png", "https://example.com/y.png"),
                    text("\" onerror=\"alert(1)\"> <script>alert(1)</script> &amp;"),
                ]),
            ]
        );
    }

    fn line(source: &str) -> Vec<Inline> {
        inline(source)
    }

    #[test]
    fn a_code_span_closes_at_a_run_as_long_as_the_one_that_opens_it_and_loses_a_space_at_each_end() {
        let code = |s: &str| Inline::Code(s.to_owned());
        assert_eq!(line("``a`b``"), vec![code("a`b")]);
        assert_eq!(line("` a `"), vec![code("a")]);
        assert_eq!(line("` `"), vec![code(" ")]);
        assert_eq!(line("`  `"), vec![code("  ")]);
        // A run of two opens nothing that closes; the one after it does.
        assert_eq!(line("``a`"), vec![text("`"), code("a")]);
        assert_eq!(line("`a``b`"), vec![code("a``b")]);
        assert_eq!(line("`a"), vec![text("`a")]);
        // Code longer than its first character closes first, even past a run right after that character.
        assert_eq!(line("`<`s> `1"), vec![code("<`s> "), text("1")]);
        assert_eq!(line("`<`"), vec![code("<")]);
    }

    #[test]
    fn strong_strikethrough_and_emphasis_start_and_end_with_something_not_a_space_and_underscores_not_inside_a_word() {
        let strong = |s: &str| Inline::Strong(vec![text(s)]);
        let em = |s: &str| Inline::Emphasis(vec![text(s)]);
        assert_eq!(line("**a**b"), vec![strong("a"), text("b")]);
        assert_eq!(line("__a__ b"), vec![strong("a"), text(" b")]);
        assert_eq!(line("~~a~~"), vec![Inline::Strike(vec![text("a")])]);
        assert_eq!(line("**a **"), vec![text("**a **")]);
        assert_eq!(line("** a**"), vec![text("** a**")]);
        assert_eq!(line("***a***"), vec![Inline::Strong(vec![text("*a")]), text("*")]);
        assert_eq!(line("*a* _b_"), vec![em("a"), text(" "), em("b")]);
        assert_eq!(line("*a *b*"), vec![text("*a "), em("b")]);
        assert_eq!(line("x_a_ a__b__ __a__b _a_b"), vec![text("x_a_ a__b__ __a__b _a_b")]);
        assert_eq!(
            line("**a *b* c**"),
            vec![Inline::Strong(vec![text("a "), em("b"), text(" c")])]
        );
        assert_eq!(line("\\*a\\* \\# \\あ"), vec![text("*a* # \\あ")]);
    }

    #[test]
    fn a_link_s_address_holds_a_pair_of_parentheses_and_leaves_out_its_title_and_a_bare_one_what_ends_a_sentence() {
        assert_eq!(line("[a](b(c)d)"), vec![link("a", "b(c)d")]);
        assert_eq!(line("[a](b \"題\")"), vec![link("a", "b")]);
        assert_eq!(line("[a](b c)"), vec![text("[a](b c)")]);
        assert_eq!(line("[](b)"), vec![text("[](b)")]);
        assert_eq!(
            line("[**太字**](u)"),
            vec![Inline::Link {
                label: vec![Inline::Strong(vec![text("太字")])],
                url: "u".to_owned(),
            }]
        );
        assert_eq!(
            line("![](u)"),
            vec![Inline::Image {
                alt: String::new(),
                url: "u".to_owned(),
            }]
        );
        assert_eq!(
            line("見て https://a.b/c. と"),
            vec![text("見て "), link("https://a.b/c", "https://a.b/c"), text(". と")]
        );
        assert_eq!(
            line("(https://a.b/c)"),
            vec![text("("), link("https://a.b/c", "https://a.b/c"), text(")")]
        );
        assert_eq!(
            line("<mailto:x@y> <ftp://z>"),
            vec![link("mailto:x@y", "mailto:x@y"), text(" <ftp://z>")]
        );
        assert_eq!(line("https://"), vec![text("https://")]);
    }

    fn heading(level: u8, spans: Vec<Inline>) -> Block {
        Block::Heading { level, spans }
    }

    #[test]
    fn a_heading_takes_up_to_three_spaces_and_six_marks_and_leaves_out_those_that_close_it() {
        assert_eq!(parse("# a #"), vec![heading(1, vec![text("a")])]);
        assert_eq!(parse("   ###### a"), vec![heading(6, vec![text("a")])]);
        assert_eq!(parse("## a#"), vec![heading(2, vec![text("a#")])]);
        assert_eq!(parse("#"), vec![heading(1, vec![])]);
        // The text is as short as it can be: the closing marks cannot be all of it.
        assert_eq!(parse("# #"), vec![heading(1, vec![text("#")])]);
        assert_eq!(parse("#a"), vec![para(vec![text("#a")])]);
        assert_eq!(parse("####### a"), vec![para(vec![text("####### a")])]);
        assert_eq!(parse("    # a"), vec![para(vec![text("# a")])]);
    }

    #[test]
    fn rules_fences_and_quotes_are_read_as_gasho_web_s_card_reads_them() {
        assert_eq!(parse("***\n- - -\n___"), vec![Block::Rule, Block::Rule, Block::Rule]);
        assert_eq!(parse("**"), vec![para(vec![text("**")])]);
        let code = |lang: &str, code: &str, open: bool| Block::CodeBlock {
            lang: lang.to_owned(),
            code: code.to_owned(),
            open: Some(open),
        };
        assert_eq!(
            parse("~~~\nx\n~~~~\nafter"),
            vec![code("text", "x", false), para(vec![text("after")])]
        );
        // A fence closes only with its own character, as long as it; the text may end inside one, which is open.
        assert_eq!(parse("````rs\n```\n~~~~"), vec![code("rs", "```\n~~~~", true)]);
        // The indent of the fence is taken off its lines, as far as they have it.
        assert_eq!(parse("  ```\n    x\n y\n  ```"), vec![code("text", "  x\ny", false)]);
        // Not a fence: a backtick follows it. In the line, the runs of three and two close nothing; the one after them does.
        assert_eq!(
            parse("```a`b"),
            vec![para(vec![text("``"), Inline::Code("a".to_owned()), text("b")])]
        );
        // A line without ">" goes on the quote's paragraph, and a quote holds blocks.
        assert_eq!(
            parse("> a\nb\n\nc"),
            vec![
                Block::Quote(vec![para(vec![text("a"), Inline::Break, text("b")])]),
                para(vec![text("c")])
            ]
        );
        assert_eq!(
            parse("> # 題\n> - x"),
            vec![Block::Quote(vec![
                heading(1, vec![text("題")]),
                list(false, 1, vec![item(None, vec![para(vec![text("x")])])])
            ])]
        );
        // Raw HTML is text, each newline a line break.
        assert_eq!(
            parse("<div>\n**x**\n</div>"),
            vec![para(vec![
                text("<div>"),
                Inline::Break,
                Inline::Strong(vec![text("x")]),
                Inline::Break,
                text("</div>")
            ])]
        );
    }

    #[test]
    fn a_list_goes_on_over_a_blank_line_to_what_belongs_to_it_and_its_items_take_lazy_lines() {
        assert_eq!(
            parse("- a\n\n  b\nc\n- d\n\nnext"),
            vec![
                list(
                    false,
                    1,
                    vec![
                        item(
                            None,
                            vec![para(vec![text("a")]), para(vec![text("b"), Inline::Break, text("c")])]
                        ),
                        item(None, vec![para(vec![text("d")])]),
                    ],
                ),
                para(vec![text("next")]),
            ]
        );
        // A list of the other kind is a list of its own; an ordered one counts from its first number.
        assert_eq!(
            parse("1) a\n- b\n0. c"),
            vec![
                list(true, 1, vec![item(None, vec![para(vec![text("a")])])]),
                list(false, 1, vec![item(None, vec![para(vec![text("b")])])]),
                list(true, 0, vec![item(None, vec![para(vec![text("c")])])]),
            ]
        );
        // An item with nothing in it, and a box with no space after it, which is not a task's.
        assert_eq!(
            parse("-\n- [x]a"),
            vec![list(
                false,
                1,
                vec![item(None, vec![]), item(None, vec![para(vec![text("[x]a")])])]
            )]
        );
        // Ten digits are not a number of a list.
        assert_eq!(parse("1234567890. a"), vec![para(vec![text("1234567890. a")])]);
    }

    #[test]
    fn a_table_s_rows_have_a_cell_for_each_column_and_a_pipe_in_code_or_escaped_does_not_split_them() {
        assert_eq!(
            parse("a | b\n--|:-:\n1 |\n`x|y` | 2 | 3\nno pipe"),
            vec![
                Block::Table(Table {
                    aligns: vec![None, Some(Alignment::Center)],
                    head: vec![vec![text("a")], vec![text("b")]],
                    rows: vec![
                        vec![vec![text("1")], vec![]],
                        vec![vec![Inline::Code("x|y".to_owned())], vec![text("2")]],
                    ],
                }),
                // A line without a pipe ends it.
                para(vec![text("no pipe")]),
            ]
        );
        assert_eq!(split_row("| a | b |"), ["a", "b"]);
        assert_eq!(split_row("| a | |"), ["a", ""]);
        assert_eq!(split_row("a \\| b"), ["a | b"]);
        assert!(!is_delimiter_row("| -- || -- |"));
        assert!(!is_delimiter_row("|"));
        assert!(is_delimiter_row(" |:--|--:| "));
    }
}
