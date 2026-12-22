// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#727 on what reads an archive. The files are in `tests/fixtures/archive/`:
//! `folders.*` hold the same files, and the password of `password*` is `secret`.

use std::io::{Cursor, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::super::formats::{Contents, Format};
use super::{BROKEN, BROKEN_FILE, Listing, NO_FILE, PASSWORD, UNSUPPORTED, read, take};

const FOLDERS: [&str; 3] = ["folders.zip", "folders.tar.gz", "folders.7z"];

fn fixture(name: &str) -> Vec<u8> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/archive");
    std::fs::read(folder.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn listed(name: &str, bytes: &[u8]) -> Listing {
    match read(bytes.to_vec(), 0) {
        Contents::Archive(listing) => listing,
        other => panic!("{name}: {other:?}"),
    }
}

/// The rows as they are seen: `docs/`, and `  notes.txt 16` in it.
fn seen(listing: &Listing) -> Vec<String> {
    (listing.rows.iter())
        .map(|row| {
            let end = row.file.map_or("/".into(), |file| format!(" {}", file.size));
            format!("{}{}{end}", "  ".repeat(row.depth), row.name)
        })
        .collect()
}

fn taken(bytes: &[u8], listing: &Listing, name: &str) -> Result<Vec<u8>, &'static str> {
    let row = listing.rows.iter().find(|row| row.name == name);
    let file = row
        .and_then(|row| row.file)
        .unwrap_or_else(|| panic!("{name} is a file"));
    let mut taken = Vec::new();
    take(bytes, file.part, &mut taken).map(|()| taken)
}

fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in files {
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.start_file(*name, stored).unwrap();
        zip.write_all(body).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

// Condition 1.
#[test]
fn a_zip_a_tar_gz_and_a_7z_are_listed_in_their_folders_with_how_many_files_and_how_large() {
    for name in FOLDERS {
        assert_eq!(Format::of(name).unwrap().id, "archive", "{name}");
        let bytes = fixture(name);
        let listing = listed(name, &bytes);
        assert_eq!(
            seen(&listing),
            [
                "docs/",
                "  old/",
                "    a.txt 2",
                "  notes.txt 16",
                "empty/",
                "images/",
                "  shot.png 98",
                "README.md 9",
            ],
            "{name}"
        );
        assert_eq!((listing.files, listing.size, listing.cut), (4, 125, false), "{name}");
        assert!(listing.rows.iter().all(|row| row.modified.is_some()), "{name}");
        // The file pressed is the one taken out, also of a 7z, where those before it are compressed with it.
        assert_eq!(taken(&bytes, &listing, "shot.png"), Ok(fixture("shot.png")), "{name}");
        assert_eq!(taken(&bytes, &listing, "a.txt").map(|text| text.len()), Ok(2), "{name}");
    }
    let zip = listed("folders.zip", &fixture("folders.zip"));
    assert_eq!(zip.rows[0].modified.as_deref(), Some("2025/12/14 15:07:06"));
}

#[test]
fn an_archive_is_told_by_its_name_whatever_its_case_and_a_gz_alone_is_none() {
    for name in ["A.ZIP", "a.Tar.Gz", "a.tgz", "a.7Z"] {
        assert_eq!(Format::of(name).unwrap().id, "archive", "{name}");
    }
    for name in ["a.gz", "tar.gz", "zip", "a.zip.txt"] {
        assert_ne!(Format::of(name).unwrap().id, "archive", "{name}");
    }
}

#[test]
fn a_folder_that_only_the_names_of_its_files_tell_is_listed() {
    let bytes = zip(&[("b/c/2.txt", b"2"), ("a.txt", b"a"), ("b/1.txt", b"1")]);
    assert_eq!(
        seen(&listed("a zip with no folder", &bytes)),
        ["b/", "  c/", "    2.txt 1", "  1.txt 1", "a.txt 1"]
    );
}

// Condition 3. `表`, `予` and `ソ` end as `\` does in Shift_JIS, which is no folder's end there.
#[test]
fn the_names_of_a_zip_in_shift_jis_are_read_as_they_were_written() {
    let bytes = fixture("shift-jis.zip");
    let listing = listed("shift-jis.zip", &bytes);
    assert_eq!(
        seen(&listing),
        ["資料/", "  予定ソ/", "    一覧.txt 7", "  表.txt 10", "表 2"]
    );
    assert_eq!(taken(&bytes, &listing, "表").map(|text| text.len()), Ok(2));
}

// Condition 4.
#[test]
fn a_file_with_a_password_is_listed_and_not_opened() {
    let bytes = fixture("password.zip");
    let listing = listed("password.zip", &bytes);
    assert_eq!(seen(&listing), ["aes.txt 7", "open.txt 5", "zipcrypto.txt 7"]);
    assert_eq!(taken(&bytes, &listing, "aes.txt"), Err(PASSWORD));
    assert_eq!(taken(&bytes, &listing, "zipcrypto.txt"), Err(PASSWORD));
    assert_eq!(taken(&bytes, &listing, "open.txt").map(|text| text.len()), Ok(5));

    let bytes = fixture("password.7z");
    let listing = listed("password.7z", &bytes);
    assert_eq!(seen(&listing), ["aes.txt 7"]);
    assert_eq!(taken(&bytes, &listing, "aes.txt"), Err(PASSWORD));

    // The names of its files are under the password too.
    assert_eq!(
        read(fixture("password-names.7z"), 0),
        Contents::Refused(PASSWORD.into())
    );
}

// Condition 6: what is listed is the name, and `inner.rs` saves the file where the person says.
#[test]
fn a_name_that_leads_outside_is_listed_as_it_is_and_its_file_is_only_given() {
    let bytes = fixture("outside.zip");
    let listing = listed("outside.zip", &bytes);
    assert_eq!(
        seen(&listing),
        [
            "../",
            "  ../",
            "    evil.txt 5",
            "  up.txt 3",
            "etc/",
            "  abs.txt 4",
            "here.txt 5",
        ]
    );
    for (name, size) in [("evil.txt", 5), ("up.txt", 3), ("abs.txt", 4), ("here.txt", 5)] {
        assert_eq!(taken(&bytes, &listing, name).map(|text| text.len()), Ok(size), "{name}");
    }
}

#[test]
fn a_link_is_listed_and_not_followed() {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::Symlink);
    header.set_size(0);
    tar.append_link(&mut header, "passwd", "/etc/passwd").unwrap();
    let bytes = tar.into_inner().unwrap().finish().unwrap();
    let listing = listed("a link", &bytes);
    assert_eq!(seen(&listing), ["passwd 0"]);
    assert_eq!(taken(&bytes, &listing, "passwd"), Err(NO_FILE));
}

#[test]
fn a_file_compressed_in_a_way_that_is_not_read_is_not_said_to_be_broken() {
    const BZIP2: u8 = 12;
    let mut bytes = zip(&[("a.txt", b"hello")]);
    // How the file is compressed, in the list at the end of the zip.
    let list = bytes.windows(4).position(|part| part == b"PK\x01\x02").unwrap();
    bytes[list + 10] = BZIP2;
    let listing = listed("a zip of bzip2", &bytes);
    assert_eq!(seen(&listing), ["a.txt 5"]);
    assert_eq!(taken(&bytes, &listing, "a.txt"), Err(UNSUPPORTED));
}

// Condition 7.
#[test]
fn a_broken_archive_is_refused() {
    for name in FOLDERS {
        let bytes = fixture(name);
        for end in [bytes.len() / 2, 8] {
            assert_eq!(
                read(bytes[..end].to_vec(), 0),
                Contents::Refused(BROKEN.into()),
                "{end} bytes of {name}"
            );
        }
    }
    for bytes in [&b""[..], b"PK\x03\x04", b"no archive"] {
        assert_eq!(read(bytes.to_vec(), 0), Contents::Refused(BROKEN.into()), "{bytes:?}");
    }

    // Only what is in the file is broken.
    let mut bytes = zip(&[("a.txt", b"hello")]);
    let at = bytes.windows(5).position(|part| part == b"hello").unwrap();
    bytes[at] = b'j';
    let listing = listed("a zip whose file is broken", &bytes);
    assert_eq!(taken(&bytes, &listing, "a.txt"), Err(BROKEN_FILE));
}
