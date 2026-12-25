// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An eml: a mail as it was sent (RFC 5322 and MIME).

use std::borrow::Cow;

use mail_parser::{
    Address, AddressList, Charset, DateTime, Header, HeaderName, Mailbox, Message, MessageParser, MessagePart, PartKind,
};

use super::{Attachment, BROKEN, Mail, NO_CONTENTS, SEALED, guessed, here, html_text, person};

pub(super) fn read(bytes: &[u8]) -> Result<Mail, &'static str> {
    let message = parsed(bytes)?;
    let attachments = attachments(&message).enumerate().map(|(at, part)| {
        let again = headers_again(&part);
        let name = match &again {
            Some(again) => again.attachment_name(),
            None => part.attachment_name(),
        };
        match part.nested() {
            Some(mail) => {
                let again = headers_again(&mail.root_part());
                let subject = again.as_ref().map_or(mail.subject(), |again| again.subject());
                Attachment::mail(at, name.or(subject).unwrap_or_default(), ".eml", part.decoded_len())
            }
            None => Attachment::new(at, name.unwrap_or_default(), extension(&part), part.decoded_len()),
        }
    });
    let again = headers_again(&message.root_part());
    let headers = again.as_ref().unwrap_or(&message).headers();
    let date = headers.get(HeaderName::Date).and_then(|date| sent(&date));
    Ok(Mail {
        subject: headers.subject().unwrap_or_default().to_owned(),
        from: people(headers.from().into_iter()),
        to: people(headers.all_to()),
        cc: people(headers.all_cc()),
        date: date.map(|date| here(date.to_timestamp())).unwrap_or_default(),
        attachments: attachments.collect(),
        body: body(&message),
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
fn headers_again(part: &MessagePart<'_>) -> Option<Message<'static>> {
    let mut headers = guessed(part.raw_headers());
    let lower = headers.to_ascii_lowercase();
    // Python's name of Shift_JIS, as RFC 2047 and RFC 2231 have it.
    for name in ["?cp932?", "=cp932'"] {
        for (at, _) in lower.match_indices(name) {
            headers.to_mut().replace_range(at + 1..at + 6, "ms932");
        }
    }
    match headers {
        Cow::Borrowed(_) => None,
        Cow::Owned(headers) => MessageParser::default().parse_owned(headers.into_bytes()),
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

fn body(message: &Message<'_>) -> String {
    let mut texts: Vec<String> = message.text_body().filter_map(|part| text(&part)).collect();
    // Some mail programs leave the text empty beside their HTML.
    if texts.first().is_none_or(|text| text.trim().is_empty()) {
        texts = message.html_body().filter_map(|part| text(&part)).collect();
    }
    texts.join("\n")
}

/// The text of `part`, if it is one.
fn text(part: &MessagePart<'_>) -> Option<String> {
    if !part.is_text() {
        return None;
    }
    let kind = part.content_type();
    let said = |name| kind.and_then(|kind| kind.attribute(name)).unwrap_or_default();
    let bytes = part.decoded();
    let text = match Charset::from_label(said("charset").as_bytes()) {
        Some(charset) if !(is_ascii(said("charset")) && is_more_than_roman(&bytes)) => charset.decode(&bytes),
        _ => guessed(&bytes),
    };
    Some(if matches!(part.kind(), PartKind::Html) {
        html_text(&text)
    } else if said("format").eq_ignore_ascii_case("flowed") {
        unfolded(&text, said("delsp").eq_ignore_ascii_case("yes"))
    } else {
        text.into_owned()
    })
}

/// Whether `charset` is ASCII, which some programs say of any text.
fn is_ascii(charset: &str) -> bool {
    let charset = charset.to_ascii_lowercase();
    charset.contains("ascii") || charset.starts_with("ansi_x3.4")
}

/// Whether `bytes` are not ASCII with a few letters of Windows' own among them, as those with accents.
fn is_more_than_roman(bytes: &[u8]) -> bool {
    bytes.contains(&0x1b) || bytes.windows(2).any(|two| !two[0].is_ascii() && !two[1].is_ascii())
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
    message.root().parts().filter(|part| {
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
