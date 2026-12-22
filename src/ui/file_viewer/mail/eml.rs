// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An eml: a mail as it was sent (RFC 5322 and MIME).

use std::borrow::Cow;

use mail_parser::{AddressList, DateTime, Message, MessageParser, MessagePart, html_to_text};

use super::{Attachment, BROKEN, Mail, NO_CONTENTS, here, person};

pub(super) fn read(bytes: &[u8]) -> Result<Mail, &'static str> {
    let message = parsed(bytes)?;
    let mut body = joined(message.text_bodies());
    if body.trim().is_empty() {
        // Some mail programs leave the text empty beside their HTML.
        body = joined(message.html_bodies().map(|html| Cow::from(html_to_text(&html))));
    }
    let attachments = attachments(&message).enumerate().map(|(at, part)| {
        let name = part.attachment_name();
        match part.nested() {
            Some(mail) => {
                let name = name.or(mail.subject()).unwrap_or_default();
                Attachment::mail(at, name, ".eml", part.decoded_len())
            }
            None => Attachment::new(at, name.unwrap_or_default(), extension(&part), part.decoded_len()),
        }
    });
    let date = message.date().filter(DateTime::is_valid);
    Ok(Mail {
        subject: message.subject().unwrap_or_default().to_owned(),
        from: people(message.from()),
        to: people(message.to()),
        cc: people(message.cc()),
        date: date.map(|date| here(date.to_timestamp())).unwrap_or_default(),
        attachments: attachments.collect(),
        body,
        note: None,
    })
}

pub(super) fn take(bytes: &[u8], part: usize) -> Result<Vec<u8>, &'static str> {
    let message = parsed(bytes)?;
    let part = attachments(&message).nth(part).ok_or(NO_CONTENTS)?;
    Ok(part.decoded().into_owned())
}

/// The mail in `bytes`. mail-parser reads any file as one: one that says none of what every mail does is not.
fn parsed(bytes: &[u8]) -> Result<Message<'_>, &'static str> {
    MessageParser::default()
        .parse(bytes)
        .filter(|mail| {
            mail.from().is_some() || mail.to().is_some() || mail.subject().is_some() || mail.date().is_some()
        })
        .ok_or(BROKEN)
}

/// The files of a mail: those attached to it, and the pictures shown in its text.
fn attachments<'a>(message: &'a Message<'_>) -> impl Iterator<Item = MessagePart<'a>> {
    message.root().parts().filter(|part| {
        let shown = part.in_text_body() || part.in_html_body();
        part.is_attachment() || (shown && !part.is_text())
    })
}

fn joined<'a>(texts: impl Iterator<Item = Cow<'a, str>>) -> String {
    texts.collect::<Vec<_>>().join("\n")
}

fn people(list: Option<AddressList<'_>>) -> String {
    list.iter()
        .flat_map(|list| list.mailboxes())
        .map(|who| person(who.name().unwrap_or_default(), who.address().unwrap_or_default()))
        .collect::<Vec<_>>()
        .join(", ")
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
        "plain" => ".txt",
        "png" => ".png",
        "svg+xml" => ".svg",
        "tiff" => ".tiff",
        "webp" => ".webp",
        _ => "",
    }
}
