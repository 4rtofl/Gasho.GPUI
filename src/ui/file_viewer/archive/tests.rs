// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#727 on what reads an archive. The files are in `tests/fixtures/archive/`:
//! `folders.*` hold the same files, and the password of `password*` is `secret`.

use std::io::{Cursor, Read, Write};
use std::path::Path;

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use gasho_gpui::local_time::{date_time, offset_seconds};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::super::formats::{Contents, Format};
use super::{BROKEN, BROKEN_FILE, Listing, NO_FILE, PASSWORD, SPLIT, TOO_MUCH_MEMORY, UNSUPPORTED, read, take};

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

/// `at`, in seconds since the epoch, as the clock of this computer shows it.
fn here(at: i64) -> String {
    date_time(at as f64 * 1000., offset_seconds(at))
}

fn gzip(bytes: &[u8], how: Compression) -> Vec<u8> {
    let mut gzip = GzEncoder::new(Vec::new(), how);
    gzip.write_all(bytes).unwrap();
    gzip.finish().unwrap()
}

/// The tar in the `tar.gz` of [`FOLDERS`].
fn tar_of_folders() -> Vec<u8> {
    let mut tar = Vec::new();
    GzDecoder::new(&fixture("folders.tar.gz")[..])
        .read_to_end(&mut tar)
        .unwrap();
    tar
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
        // As the clock of this computer shows it, wherever the archive was made.
        let modified = here(1_765_692_425);
        assert!(
            listing.rows.iter().all(|row| row.modified.as_ref() == Some(&modified)),
            "{name}: {modified}"
        );
        // The file pressed is the one taken out, also of a 7z, where those before it are compressed with it.
        assert_eq!(taken(&bytes, &listing, "shot.png"), Ok(fixture("shot.png")), "{name}");
        assert_eq!(taken(&bytes, &listing, "a.txt").map(|text| text.len()), Ok(2), "{name}");
    }
}

// Made where the clock is 5:45 ahead of UTC: by the `zip` of macOS and Linux, and by `ditto`, as the Finder does.
#[test]
fn a_zip_made_in_another_time_zone_says_when_its_file_was_changed_by_the_clock_here() {
    for name in ["kathmandu.zip", "ditto.zip"] {
        let listing = listed(name, &fixture(name));
        assert_eq!(listing.rows[0].modified, Some(here(1_765_704_125)), "{name}");
    }

    // One that keeps only what the clock showed there says that.
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let at = zip::DateTime::from_date_and_time(2025, 12, 14, 9, 7, 6).unwrap();
    zip.start_file("a.txt", SimpleFileOptions::default().last_modified_time(at))
        .unwrap();
    let listing = listed("a zip of no time zone", &zip.finish().unwrap().into_inner());
    assert_eq!(listing.rows[0].modified.as_deref(), Some("2025/12/14 9:07:06"));
}

// macOS (the Finder and `ditto`) keeps the last 16 bits of the count of the files, and says nothing of the rest.
#[test]
fn a_zip_of_more_files_than_its_end_can_count_is_listed_whole() {
    const FILES: usize = 65_536 + 3;
    let names: Vec<String> = (0..FILES).map(|at| format!("{at}.txt")).collect();
    let files: Vec<(&str, &[u8])> = names.iter().map(|name| (&name[..], &b"a"[..])).collect();
    let mut bytes = zip(&files);
    // Its count in 64 bits is taken away.
    let list = bytes.windows(4).position(|part| part == b"PK\x01\x02").unwrap();
    let end = bytes.windows(4).rposition(|part| part == b"PK\x06\x06").unwrap();
    bytes.truncate(end);
    bytes.extend_from_slice(b"PK\x05\x06\0\0\0\0\x03\0\x03\0");
    bytes.extend_from_slice(&u32::try_from(end - list).unwrap().to_le_bytes());
    bytes.extend_from_slice(&u32::try_from(list).unwrap().to_le_bytes());
    bytes.extend_from_slice(&[0, 0]);
    let listing = listed("a zip of many files", &bytes);
    assert_eq!((listing.files, listing.rows.len(), listing.cut), (FILES, FILES, false));
    assert_eq!(taken(&bytes, &listing, "65538.txt"), Ok(b"a".to_vec()));
}

// The list is under the longest answer of the process that reads the file, however long its names are.
#[test]
fn a_list_too_long_to_be_told_is_cut() {
    // Each `"` of a name takes two bytes in JSON.
    let names: Vec<String> = (0..500).map(|at| format!("{at}{}", "\"".repeat(60_000))).collect();
    let files: Vec<(&str, &[u8])> = names.iter().map(|name| (&name[..], &b"a"[..])).collect();
    let listing = listed("a zip of long names", &zip(&files));
    assert_eq!((listing.files, listing.cut), (500, true));
    let told = serde_json::to_string(&listing).unwrap().len();
    assert!(
        (50 * 1024 * 1024..64 * 1024 * 1024).contains(&told),
        "{} rows of {told} bytes",
        listing.rows.len()
    );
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

// As `tar` on macOS lists it: `tar` keeps the attributes of `a.txt` in `._a.txt`, and the Finder in `__MACOSX`.
#[test]
fn what_macos_keeps_beside_a_file_is_no_file_of_the_archive() {
    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for (kind, name, body) in [
        (tar::EntryType::Regular, "._.", "attributes"),
        (tar::EntryType::Directory, "./", ""),
        (tar::EntryType::Regular, "._src", "attributes"),
        (tar::EntryType::Directory, "src/", ""),
        (tar::EntryType::Regular, "src/._a.txt", "attributes"),
        (tar::EntryType::Regular, "src/a.txt", "a"),
        (tar::EntryType::Regular, "src/._alone", "mine"),
    ] {
        let mut header = tar::Header::new_ustar();
        header.set_entry_type(kind);
        header.set_size(body.len() as u64);
        tar.append_data(&mut header, name, body.as_bytes()).unwrap();
    }
    let listing = listed("a tar.gz of macOS", &tar.into_inner().unwrap().finish().unwrap());
    assert_eq!(seen(&listing), ["src/", "  ._alone 4", "  a.txt 1"]);
    assert_eq!((listing.files, listing.size), (2, 5));

    let finder = zip(&[
        ("src/", b""),
        ("src/a.txt", b"a"),
        ("__MACOSX/", b""),
        ("__MACOSX/._src", b"attributes"),
        ("__MACOSX/src/", b""),
        ("__MACOSX/src/._a.txt", b"attributes"),
    ]);
    let listing = listed("a zip of the Finder", &finder);
    assert_eq!(seen(&listing), ["src/", "  a.txt 1"]);
    assert_eq!((listing.files, listing.size), (1, 1));

    // What is of no file there is shown, wherever it is.
    let other = zip(&[
        ("a.txt", b"a"),
        ("__MACOSX/b.txt", b"mine"),
        ("__MACOSX/._b.txt", b"mine"),
    ]);
    assert_eq!(
        seen(&listed("a zip with a folder of that name", &other)),
        ["__MACOSX/", "  ._b.txt 4", "  b.txt 4", "a.txt 1"]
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

#[test]
fn the_names_of_a_zip_made_on_windows_in_the_west_are_read_as_they_were_written() {
    let mut bytes = zip(&[("?t?.txt", b"1"), ("a.txt", b"a")]);
    // `é` in the code page 437; it begins a letter in Shift_JIS, which `.` does not end.
    while let Some(at) = bytes.windows(7).position(|part| part == b"?t?.txt") {
        (bytes[at], bytes[at + 2]) = (0x82, 0x82);
    }
    let listing = listed("a zip in the code page 437", &bytes);
    assert_eq!(seen(&listing), ["a.txt 1", "été.txt 1"]);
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

    // Among files with a password, an empty one has nothing under it.
    let bytes = fixture("empty-between.7z");
    let listing = listed("empty-between.7z", &bytes);
    assert_eq!(seen(&listing), ["a.txt 5", "empty.txt 0", "z.txt 3"]);
    assert_eq!(taken(&bytes, &listing, "empty.txt"), Ok(Vec::new()));
    assert_eq!(taken(&bytes, &listing, "z.txt"), Err(PASSWORD));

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
    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::Symlink);
    header.set_size(0);
    tar.append_link(&mut header, "passwd", "/etc/passwd").unwrap();
    let bytes = tar.into_inner().unwrap().finish().unwrap();
    let listing = listed("a link", &bytes);
    assert_eq!(seen(&listing), ["passwd 0"]);
    assert_eq!(taken(&bytes, &listing, "passwd"), Err(NO_FILE));

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.add_symlink("passwd", "/etc/passwd", SimpleFileOptions::default())
        .unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    let listing = listed("a link in a zip", &bytes);
    assert_eq!(taken(&bytes, &listing, "passwd"), Err(NO_FILE));

    let bytes = fixture("link.7z");
    let listing = listed("link.7z", &bytes);
    assert_eq!(taken(&bytes, &listing, "passwd"), Err(NO_FILE));
    assert_eq!(taken(&bytes, &listing, "a.txt"), Ok(b"hello".to_vec()));
}

// As GNU tar and the `tar` of macOS keep a file with holes: under another name, where its data go before them.
#[test]
fn a_file_with_holes_in_a_tar_gz_is_listed_and_taken_out_as_it_was() {
    let bytes = fixture("holes.tar.gz");
    let listing = listed("holes.tar.gz", &bytes);
    assert_eq!(seen(&listing), ["d/", "  holes.db 10240"]);
    let mut holes = vec![0; 10240];
    holes[..4].copy_from_slice(b"head");
    holes[4096..4100].copy_from_slice(b"tail");
    assert_eq!(taken(&bytes, &listing, "holes.db"), Ok(holes));

    // Its older ways, where the holes are told apart from the data: a file of the data alone is not given for it.
    for name in ["holes-0.0.tar.gz", "holes-0.1.tar.gz"] {
        let bytes = fixture(name);
        let listing = listed(name, &bytes);
        let last = seen(&listing).pop();
        assert_eq!(last.as_deref(), Some("holes.db 41943040"), "{name}");
        assert_eq!(listing.files, 1, "{name}");
        assert_eq!(taken(&bytes, &listing, "holes.db"), Err(UNSUPPORTED), "{name}");
    }
}

// `tar` keeps a file of two names once, and only says of the second what the first is.
#[test]
fn a_file_of_two_names_in_a_tar_gz_is_listed_and_taken_out_by_either() {
    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    let mut header = tar::Header::new_ustar();
    header.set_size(5);
    tar.append_data(&mut header, "src/a.txt", &b"hello"[..]).unwrap();
    for (name, of) in [("src/b.txt", "src/a.txt"), ("src/c.txt", "gone.txt")] {
        let mut header = tar::Header::new_ustar();
        header.set_entry_type(tar::EntryType::Link);
        header.set_size(0);
        tar.append_link(&mut header, name, of).unwrap();
    }
    let bytes = tar.into_inner().unwrap().finish().unwrap();
    let listing = listed("a file of two names", &bytes);
    assert_eq!(seen(&listing), ["src/", "  a.txt 5", "  b.txt 5", "  c.txt 0"]);
    assert_eq!(taken(&bytes, &listing, "b.txt"), Ok(b"hello".to_vec()));
    assert_eq!(taken(&bytes, &listing, "c.txt"), Err(NO_FILE));
}

#[test]
fn what_git_says_of_a_whole_tar_gz_is_no_file_of_it() {
    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for (kind, name, body) in [
        (tar::EntryType::XGlobalHeader, "pax_global_header", "14 comment=ab\n"),
        (tar::EntryType::Regular, "a.txt", "hello"),
    ] {
        let mut header = tar::Header::new_ustar();
        header.set_entry_type(kind);
        header.set_size(body.len() as u64);
        tar.append_data(&mut header, name, body.as_bytes()).unwrap();
    }
    let bytes = tar.into_inner().unwrap().finish().unwrap();
    let listing = listed("a tar.gz of git", &bytes);
    assert_eq!(seen(&listing), ["a.txt 5"]);
    assert_eq!(taken(&bytes, &listing, "a.txt"), Ok(b"hello".to_vec()));
}

// As the Python of macOS, 3.9, writes it: the time is in the extended header alone.
#[test]
fn when_a_file_of_a_tar_gz_was_changed_is_read_from_its_extended_header() {
    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for (kind, name, body) in [
        (
            tar::EntryType::XHeader,
            "PaxHeader/a.txt",
            "28 mtime=1798229600.7912445\n",
        ),
        (tar::EntryType::Regular, "a.txt", "hello"),
    ] {
        let mut header = tar::Header::new_ustar();
        header.set_entry_type(kind);
        header.set_size(body.len() as u64);
        tar.append_data(&mut header, name, body.as_bytes()).unwrap();
    }
    let bytes = tar.into_inner().unwrap().finish().unwrap();
    let listing = listed("a tar.gz of Python", &bytes);
    assert_eq!(seen(&listing), ["a.txt 5"]);
    assert_eq!(listing.rows[0].modified, Some(here(1_798_229_600)));
}

#[test]
fn a_tar_gz_packed_in_parts_or_with_something_after_it_is_listed() {
    let whole = fixture("folders.tar.gz");
    let listing = listed("folders.tar.gz", &whole);
    let tar = tar_of_folders();
    let (first, second) = tar.split_at(700);
    let parts = [first, second].map(|part| gzip(part, Compression::fast())).concat();
    assert_eq!(listed("in parts", &parts), listing);
    assert_eq!(taken(&parts, &listing, "shot.png"), Ok(fixture("shot.png")));
    for after in [&[0_u8; 512][..], &b"after"[..]] {
        assert_eq!(
            listed("with something after it", &[&whole[..], after].concat()),
            listing
        );
    }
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

    let bytes = fixture("ppmd.7z");
    let listing = listed("ppmd.7z", &bytes);
    assert_eq!(seen(&listing), ["a.txt 5"]);
    assert_eq!(taken(&bytes, &listing, "a.txt"), Err(UNSUPPORTED));
}

#[test]
fn the_last_part_of_a_zip_split_in_parts_is_not_said_to_be_broken() {
    let mut bytes = zip(&[("a.txt", b"hello")]);
    // Which of the parts it is, and which one the list is in, from 0.
    let end = bytes.windows(4).position(|part| part == b"PK\x05\x06").unwrap();
    (bytes[end + 4], bytes[end + 6]) = (1, 1);
    assert_eq!(read(bytes, 0), Contents::Refused(SPLIT.into()));
}

// Its file is said to be 1 GiB, with a dictionary of 4 GiB.
#[test]
fn a_7z_that_takes_too_much_memory_is_not_said_to_be_broken() {
    let bytes = fixture("large-dictionary.7z");
    let listing = listed("large-dictionary.7z", &bytes);
    assert_eq!(seen(&listing), ["a.bin 1073741824"]);
    assert_eq!(taken(&bytes, &listing, "a.bin"), Err(TOO_MUCH_MEMORY));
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

    // A tar.gz tells that something in it is broken, and not what.
    let mut bytes = gzip(&tar_of_folders(), Compression::none());
    listed("a tar.gz not compressed", &bytes);
    let at = bytes.windows(4).position(|part| part == b"\x89PNG").unwrap();
    bytes[at + 1] = b'p';
    assert_eq!(read(bytes, 0), Contents::Refused(BROKEN.into()));

    // Only what is in the file is broken.
    let mut bytes = zip(&[("a.txt", b"hello")]);
    let at = bytes.windows(5).position(|part| part == b"hello").unwrap();
    bytes[at] = b'j';
    let listing = listed("a zip whose file is broken", &bytes);
    assert_eq!(taken(&bytes, &listing, "a.txt"), Err(BROKEN_FILE));
}
