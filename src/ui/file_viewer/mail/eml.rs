// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An eml: a mail as it was sent (RFC 5322 and MIME).

use std::borrow::Cow;

use mail_parser::{
    Address, AddressList, Charset, DateTime, Header, HeaderName, Mailbox, Message, MessageParser, MessagePart, PartKind,
};

use super::{Attachment, BROKEN, Mail, NO_CONTENTS, SEALED, Untold, here, html_text, person, read_in};

pub(super) fn read(bytes: &[u8]) -> Result<Mail, &'static str> {
    let message = parsed(bytes)?;
    let untold = untold(&message);
    let attachments = attachments(&message).enumerate().map(|(at, part)| {
        let again = headers_again(&part, untold);
        let name = match &again {
            Some(again) => again.attachment_name(),
            None => part.attachment_name(),
        };
        match part.nested() {
            Some(mail) => {
                let again = headers_again(&mail.root_part(), untold);
                let subject = again.as_ref().map_or(mail.subject(), |again| again.subject());
                Attachment::mail(at, name.or(subject).unwrap_or_default(), ".eml", part.decoded_len())
            }
            None => Attachment::new(at, name.unwrap_or_default(), extension(&part), part.decoded_len()),
        }
    });
    let again = headers_again(&message.root_part(), untold);
    let headers = again.as_ref().unwrap_or(&message).headers();
    let date = headers.get(HeaderName::Date).and_then(|date| sent(&date));
    Ok(Mail {
        subject: headers.subject().unwrap_or_default().to_owned(),
        from: people(headers.from().into_iter()),
        to: people(headers.all_to()),
        cc: people(headers.all_cc()),
        date: date.map(|date| here(date.to_timestamp())).unwrap_or_default(),
        attachments: attachments.collect(),
        body: body(&message, untold),
        note: message.is_content_type("multipart", "encrypted").then(|| SEALED.into()),
    })
}

pub(super) fn take(bytes: &[u8], part: usize) -> Result<Vec<u8>, &'static str> {
    let message = parsed(bytes)?;
    let part = attachments(&message).nth(part).ok_or(NO_CONTENTS)?;
    Ok(part.decoded().into_owned())
}

/// The mail in `bytes`. mail-parser reads any file as one: one that says none of what every mail does is not.
fn parsed(bytes: &[u8]) -> Result<Message<'_>, &'static str> {
    // What an editor or a script may put before the first of its lines would end the headers there.
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes).trim_ascii_start();
    MessageParser::default()
        .parse(bytes)
        .filter(|mail| {
            mail.from().is_some() || mail.to().is_some() || mail.subject().is_some() || mail.date().is_some()
        })
        .ok_or(BROKEN)
}

/// The headers of `part` in UTF-8, when they are as they were written in another encoding, which mail-parser takes for
/// UTF-8, or name one by a name that it does not know.
fn headers_again(part: &MessagePart<'_>, untold: Charset) -> Option<Message<'static>> {
    let headers = read_in(part.raw_headers(), untold);
    let named = with_known_names(&headers);
    if matches!(headers, Cow::Borrowed(_)) && named == *headers {
        return None;
    }
    MessageParser::default().parse_owned(named.into_bytes())
}

/// `headers` with the names of the encodings that mail-parser knows, in `=?cp932?B?…?=` (RFC 2047) and in
/// `filename*=cp932''…` (RFC 2231).
fn with_known_names(headers: &str) -> String {
    let mut known = String::with_capacity(headers.len());
    let mut rest = headers;
    while let Some(at) = rest.find('=') {
        let (before, after) = rest.split_at(at + 1);
        known.push_str(before);
        let (name, end) = match after.strip_prefix('?') {
            Some(after) => {
                known.push('?');
                (after, '?')
            }
            None => (after, '\''),
        };
        let past_name = |char: char| !char.is_ascii_alphanumeric() && !matches!(char, '-' | '_');
        let (name, after) = name.split_at(name.find(past_name).unwrap_or(name.len()));
        known.push_str(if after.starts_with(end) { known_name(name) } else { name });
        rest = after;
    }
    known.push_str(rest);
    known
}

/// The name that mail-parser knows of the encoding `name`, of Japanese: Python and PHP have their own.
fn known_name(name: &str) -> &str {
    if Charset::from_label(name.as_bytes()).is_some() {
        return name;
    }
    let plain = name.to_ascii_lowercase().replace(['-', '_'], "");
    let begins = |names: &[&str]| names.iter().any(|name| plain.starts_with(name));
    if begins(&["iso2022jp", "cp5022"]) {
        "iso-2022-jp"
    } else if begins(&["eucjp", "cp51932", "cp20932"]) {
        "euc-jp"
    } else if begins(&["cp932", "shiftjis", "sjis"]) {
        "shift_jis"
    } else {
        name
    }
}

/// When a mail was sent.
fn sent(date: &Header<'_>) -> Option<DateTime> {
    let mut at = date.value().as_datetime().filter(DateTime::is_valid)?;
    // Mail programs in Japan name its zone, which RFC 5322 does not know, without its hours.
    let said = date.raw_value().trim_ascii_end().to_ascii_uppercase();
    if said.ends_with(b" JST") {
        at.tz_hour = 9;
    }
    Some(at)
}

fn body(message: &Message<'_>, untold: Charset) -> String {
    let shown = |part: MessagePart<'_>| part.is_text().then(|| text(&part, untold));
    let mut texts: Vec<String> = message.text_body().filter_map(shown).collect();
    // Some mail programs leave the text empty beside their HTML.
    if texts.first().is_none_or(|text| text.trim().is_empty()) {
        texts = message.html_body().filter_map(shown).collect();
    }
    texts.extend(untyped(message).map(|part| text(&part, untold)));
    texts.join("\n")
}

/// The whole of a mail whose type is not one, as `Content-Type: text`, or that has none of the parts that it says: it is a
/// text (RFC 2045, 5.2), which mail-parser takes for a file.
fn untyped<'a>(message: &'a Message<'_>) -> Option<MessagePart<'a>> {
    let whole = message.root_part();
    let kind = whole.content_type()?;
    let is_none = match kind.ctype() {
        "multipart" => !whole.is_multipart(),
        "text" => kind.subtype().is_none(),
        _ => false,
    };
    let is_file =
        whole.attachment_name().is_some() || whole.content_disposition().is_some_and(|kind| kind.is_attachment());
    (is_none && !is_file).then_some(whole)
}

/// What is in `part`, a text.
fn text(part: &MessagePart<'_>, untold: Charset) -> String {
    let kind = part.content_type();
    let said = |name| kind.and_then(|kind| kind.attribute(name)).unwrap_or_default();
    let bytes = part.decoded();
    let text = match said_encoding(part) {
        Some(charset) => charset.decode(&bytes),
        None => read_in(&bytes, untold),
    };
    if matches!(part.kind(), PartKind::Html) {
        html_text(&text)
    } else if said("format").eq_ignore_ascii_case("flowed") {
        unfolded(&text, said("delsp").eq_ignore_ascii_case("yes"))
    } else {
        text.into_owned()
    }
}

/// The encoding that `part`, a text, says it is in. Some programs say ASCII of any text.
fn said_encoding(part: &MessagePart<'_>) -> Option<Charset> {
    let said = part.content_type()?.attribute("charset")?.to_ascii_lowercase();
    let is_ascii = said.contains("ascii") || said.starts_with("ansi_x3.4");
    Charset::from_label(said.as_bytes()).filter(|_| !is_ascii)
}

/// What the headers and the texts of `message` that neither say nor tell what they are in are in.
fn untold(message: &Message<'_>) -> Charset {
    let html = message.html_body().filter(|part| !part.in_text_body());
    let texts: Vec<MessagePart<'_>> = (message.text_body().chain(html).filter(MessagePart::is_text))
        .chain(untyped(message))
        .collect();
    let mut untold = Untold::default();
    for part in message.parts() {
        untold.add(part.raw_headers());
    }
    for part in texts.iter().filter(|part| said_encoding(part).is_none()) {
        untold.add(&part.decoded());
    }
    if untold.0.is_empty() {
        return Charset::Utf8;
    }
    // What the texts say, unless the bytes would have told it, or it has none of ASCII's.
    let is_another = |charset: &Charset| {
        use Charset::{Iso2022Jp, Replacement, Utf7, Utf8, Utf16, Utf16Be, Utf16Le};
        matches!(
            charset,
            Iso2022Jp | Replacement | Utf7 | Utf8 | Utf16 | Utf16Be | Utf16Le
        )
    };
    if let Some(charset) = (texts.iter().filter_map(said_encoding)).find(|charset| !is_another(charset)) {
        return charset;
    }
    let is_kana = |char: char| matches!(char, '\u{3041}'..='\u{30ff}');
    let is_japanese = |part: &MessagePart<'_>| {
        let said = part.content_type().and_then(|kind| kind.attribute("charset"));
        let said = Charset::from_label(known_name(said.unwrap_or_default()).as_bytes());
        matches!(said, Some(Charset::Iso2022Jp | Charset::EucJp | Charset::ShiftJis))
            || text(part, Charset::Utf8).contains(is_kana)
    };
    untold.encoding(texts.iter().any(is_japanese))
}

/// `text`, whose lines that end in a space go on in the next (RFC 3676): the space was put there too, with `delsp`.
fn unfolded(text: &str, delsp: bool) -> String {
    let mut whole = String::with_capacity(text.len());
    // How deep in quotes the line before is, when it goes on.
    let mut open = None;
    for (at, line) in text.lines().enumerate() {
        let said = line.trim_start_matches('>');
        let depth = line.len() - said.len();
        let said = said.strip_prefix(' ').unwrap_or(said);
        // The line over a signature ends in a space, and is whole.
        let signature = said == "-- ";
        if open != Some(depth) || signature {
            if at > 0 {
                whole.push('\n');
            }
            whole.push_str(&line[..depth]);
            if depth > 0 && !said.is_empty() {
                whole.push(' ');
            }
        }
        let goes_on = said.ends_with(' ') && !signature;
        let space = usize::from(goes_on && delsp);
        whole.push_str(&said[..said.len() - space]);
        open = goes_on.then_some(depth);
    }
    whole
}

/// The files of a mail: those attached to it, and the pictures shown in its text.
fn attachments<'a>(message: &'a Message<'_>) -> impl Iterator<Item = MessagePart<'a>> {
    let untyped = untyped(message).map(|part| part.id());
    message.root().parts().filter(move |part| {
        if untyped == Some(part.id()) {
            return false;
        }
        let shown = part.in_text_body() || part.in_html_body();
        // The text again, in the forms that Gmail and the Apple Watch have of their own.
        let again = part.attachment_name().is_none()
            && (part.is_content_type("text", "x-amp-html") || part.is_content_type("text", "watch-html"));
        (part.is_attachment() && !again) || (shown && !part.is_text())
    })
}

fn people<'a>(lists: impl Iterator<Item = AddressList<'a>>) -> String {
    let said = |who: Mailbox<'a>| person(who.name().unwrap_or_default(), who.address().unwrap_or_default());
    let mut people = Vec::new();
    for address in lists.flat_map(|list| list.iter()) {
        match address {
            Address::Mailbox(who) => people.push(said(who)),
            // Whom it is to is not told: `undisclosed-recipients:;`.
            Address::Group(group) if group.is_empty() => people.extend(group.name().map(str::to_owned)),
            Address::Group(group) => people.extend(group.mailboxes().map(said)),
        }
    }
    people.join(", ")
}

/// The extension of a file that its mail gives no name, by its type.
fn extension(part: &MessagePart<'_>) -> &'static str {
    let subtype = part.content_type().and_then(|kind| kind.subtype()).unwrap_or_default();
    match subtype.to_ascii_lowercase().as_str() {
        "bmp" => ".bmp",
        "calendar" => ".ics",
        "gif" => ".gif",
        "html" => ".html",
        "jpeg" => ".jpg",
        "pdf" => ".pdf",
        "pkcs7-mime" | "x-pkcs7-mime" => ".p7m",
        "plain" => ".txt",
        "png" => ".png",
        "svg+xml" => ".svg",
        "tiff" => ".tiff",
        "webp" => ".webp",
        _ => "",
    }
}
