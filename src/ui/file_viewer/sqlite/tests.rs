// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is read of a database: conditions 1 to 5, 7 and 8 of 4rtofl/Gasho.GPUI#748. That nothing is written beside it
//! (6) is tried on the app itself, in `tests/file_viewer.rs`.

use rusqlite::{Connection, MAIN_DB};

use super::super::formats::{Format, MAX_TEXT, Reads};
use super::*;

/// The bytes of a database that `sql` makes.
fn database(sql: &str) -> Vec<u8> {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch(sql).unwrap();
    db.serialize(MAIN_DB).unwrap().to_vec()
}

/// `bytes` with each `from` in them put as `to`, which is as long: in SQLite's own copy of the SQL a table was made by.
fn put_as(mut bytes: Vec<u8>, from: &[u8], to: &[u8]) -> Vec<u8> {
    for at in 0..bytes.len() - from.len() {
        if bytes[at..].starts_with(from) {
            bytes[at..at + from.len()].copy_from_slice(to);
        }
    }
    bytes
}

fn read(bytes: &[u8], part: usize) -> Contents {
    let format = Format::of("App.SQLite3").expect("a format reads it");
    let Reads::Whole(read) = format.reads else {
        panic!("it is read at once");
    };
    read(bytes.to_vec(), part)
}

#[track_caller]
fn tables(bytes: &[u8]) -> Vec<DatabaseTable> {
    match read(bytes, 0) {
        Contents::Tables { tables, .. } => tables,
        other => panic!("{other:?}"),
    }
}

#[track_caller]
fn rows(bytes: &[u8], table: usize, sort: Option<Sort>, part: usize) -> Table {
    match read(bytes, Ask { table, sort, part }.number()) {
        Contents::Rows(table) => table,
        other => panic!("{other:?}"),
    }
}

fn texts(table: &Table, column: usize) -> Vec<&str> {
    (0..table.row_count()).map(|row| table.cell(row, column).text).collect()
}

#[test]
fn a_database_is_read_as_one_whatever_the_case_of_its_name() {
    for name in ["a.db", "a.sqlite", "a.sqlite3", "売上.DB"] {
        assert_eq!(Format::of(name).map(|format| format.id), Some("sqlite"), "{name}");
    }
}

#[test]
fn a_number_tells_the_rows_asked_for_and_0_the_tables() {
    assert_eq!(Ask::of(0), None);
    let sorts = [
        None,
        Some(Sort {
            column: 0,
            descending: false,
        }),
        Some(Sort {
            column: 32_766,
            descending: true,
        }),
    ];
    for table in [0, 1, MAX_TABLES - 1] {
        for sort in sorts {
            for part in [0, 1, 50_000] {
                let ask = Ask { table, sort, part };
                assert_eq!(Ask::of(ask.number()), Some(ask));
            }
        }
    }
}

// Condition 1.
#[test]
fn the_tables_are_told_with_their_rows_and_columns_and_the_rows_of_each_are_read() {
    let bytes = database(
        r#"CREATE TABLE users (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT, score REAL);
        INSERT INTO users (name, score) VALUES ('りんご', 1), ('みかん', 2.5);
        CREATE INDEX by_name ON users (name);
        CREATE VIEW names AS SELECT name FROM users;
        CREATE TABLE "the ""orders""" (code PRIMARY KEY, upper AS (upper(code))) WITHOUT ROWID;
        INSERT INTO "the ""orders""" VALUES ('b'), ('a');
        CREATE VIRTUAL TABLE notes USING fts5(body);
        INSERT INTO notes VALUES ('hello');
        CREATE TABLE none (a);"#,
    );
    let told: Vec<_> = (tables(&bytes).into_iter())
        .map(|table| {
            let columns: Vec<String> = (table.columns.into_iter())
                .map(|column| format!("{} {}", column.name, column.kind))
                .collect();
            (table.name, table.rows, columns.join(","))
        })
        .collect();
    let told: Vec<_> = (told.iter())
        .map(|(name, rows, columns)| (name.as_str(), *rows, columns.as_str()))
        .collect();
    // Neither the view, nor what SQLite and the search keep for themselves.
    assert_eq!(
        told,
        [
            ("none", Some(0), "a "),
            ("notes", Some(1), "body "),
            ("the \"orders\"", Some(2), "code ,upper "),
            ("users", Some(2), "id INTEGER,name TEXT,score REAL"),
        ]
    );

    let users = rows(&bytes, 3, None, 0);
    assert_eq!(texts(&users, 0), ["1", "2"]);
    assert_eq!(texts(&users, 1), ["りんご", "みかん"]);
    assert_eq!(texts(&users, 2), ["1.0", "2.5"]);
    assert!(users.cell(0, 2).number && !users.cell(0, 1).number);
    assert_eq!(rows(&bytes, 0, None, 0).row_count(), 0);
    assert_eq!(texts(&rows(&bytes, 1, None, 0), 0), ["hello"]);
    let orders = rows(&bytes, 2, None, 0);
    assert_eq!((texts(&orders, 0), texts(&orders, 1)), (vec!["a", "b"], vec!["A", "B"]));
}

// Thunderbird has such a search. What it keeps is a table as any other.
#[test]
fn what_a_search_that_cannot_be_read_keeps_is_shown() {
    let bytes = database(
        "CREATE VIRTUAL TABLE mail USING fts3(body, tokenize=porter); INSERT INTO mail VALUES ('hello');
        CREATE VIRTUAL TABLE notes USING fts3(body);",
    );
    let bytes = put_as(bytes, b"porter", b"mozpor");
    let told = tables(&bytes);
    let names: Vec<_> = told.iter().map(|table| (table.name.as_str(), table.rows)).collect();
    assert_eq!(names[..2], [("mail", None), ("mail_content", Some(1))]);
    assert_eq!(names.last(), Some(&("notes", Some(0))));
    assert_eq!(texts(&rows(&bytes, 1, None, 0), 1), ["hello"]);
}

// SQLite tells the tables a search keeps for itself by their names alone.
#[test]
fn a_table_of_the_app_s_by_the_name_of_one_a_search_keeps_is_shown() {
    let bytes = database(
        "CREATE TABLE docs_content (id INTEGER PRIMARY KEY, title, body, author);
        INSERT INTO docs_content VALUES (1, 'a', 'b', 'c');
        CREATE VIRTUAL TABLE docs USING fts5(title, body, content = 'docs_content', content_rowid = 'id');
        CREATE VIRTUAL TABLE own USING fts5(title);
        CREATE TABLE pages_stat (day, views);
        CREATE VIRTUAL TABLE pages USING fts3(body);
        CREATE VIRTUAL TABLE posts USING fts4(body);",
    );
    let told = tables(&bytes);
    let names: Vec<_> = told.iter().map(|table| table.name.as_str()).collect();
    assert_eq!(names, ["docs", "docs_content", "own", "pages", "pages_stat", "posts"]);
    assert_eq!(texts(&rows(&bytes, 1, None, 0), 3), ["c"]);
}

#[test]
fn tables_by_the_names_of_what_sqlite_tells_of_tables_are_shown_with_the_others() {
    let bytes = database(
        "CREATE TABLE pragma_table_list (a); CREATE TABLE pragma_table_xinfo (b); CREATE TABLE t (v INTEGER);
        CREATE VIRTUAL TABLE search USING fts5(body);",
    );
    let told: Vec<_> = (tables(&bytes).into_iter())
        .map(|table| (table.name, table.columns[0].name.clone()))
        .collect();
    let told: Vec<_> = told
        .iter()
        .map(|(name, first)| (name.as_str(), first.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            ("pragma_table_list", "a"),
            ("pragma_table_xinfo", "b"),
            ("search", "body"),
            ("t", "v"),
        ]
    );
}

// Condition 2.
#[test]
fn of_a_million_rows_those_asked_for_alone_are_answered() {
    let bytes = database(
        "CREATE TABLE log (id INTEGER PRIMARY KEY, said TEXT);
        WITH RECURSIVE n (i) AS (VALUES (1) UNION ALL SELECT i + 1 FROM n WHERE i < 1000000)
        INSERT INTO log SELECT i, 'line ' || i FROM n;",
    );
    assert_eq!(tables(&bytes)[0].rows, Some(1_000_000));
    for (part, first, last) in [(0, "1", "1000"), (1, "1001", "2000"), (999, "999001", "1000000")] {
        let table = rows(&bytes, 0, None, part);
        assert_eq!(table.row_count(), PART);
        assert_eq!((table.cell(0, 0).text, table.cell(PART - 1, 0).text), (first, last));
        assert!(!table.is_cut());
    }
    assert_eq!(rows(&bytes, 0, None, 1000).row_count(), 0);
}

// Condition 3.
#[test]
fn all_the_rows_are_put_in_order_and_then_read_a_part_at_a_time() {
    // The rows' own order, by which those alike follow one another, is that of `id`. Left to itself, SQLite would read
    // them from the index, which has all the columns, in the opposite one.
    let bytes = database(
        "CREATE TABLE t (id INTEGER PRIMARY KEY, v COLLATE NOCASE, back) WITHOUT ROWID;
        CREATE INDEX by_back ON t (back, v);
        WITH RECURSIVE n (i) AS (VALUES (1) UNION ALL SELECT i + 1 FROM n WHERE i < 2500)
        INSERT INTO t SELECT i, CASE i % 5 WHEN 0 THEN NULL WHEN 1 THEN '' WHEN 2 THEN 'b' WHEN 3 THEN 'B' ELSE -i END,
            -i FROM n;",
    );
    let ordered = |descending| {
        let sort = Some(Sort { column: 1, descending });
        let mut ids = Vec::new();
        for part in 0..3 {
            let table = rows(&bytes, 0, sort, part);
            assert_eq!(table.row_count(), [1000, 1000, 500][part]);
            ids.extend(texts(&table, 0).into_iter().map(|id| id.parse::<usize>().unwrap()));
        }
        ids
    };
    let of = |rest: usize| (1..=2500usize).filter(move |id| id % 5 == rest);
    // Numbers by how large they are, then texts by their letters; what has nothing is last either way.
    let up: Vec<usize> = (of(4).rev())
        .chain(of(3))
        .chain(of(2))
        .chain(of(1))
        .chain(of(0))
        .collect();
    let down: Vec<usize> = of(2).chain(of(3)).chain(of(4)).chain(of(1)).chain(of(0)).collect();
    assert_eq!(ordered(false), up);
    assert_eq!(ordered(true), down);
}

// Conditions 4 and 5.
#[test]
fn nothing_an_empty_text_and_bytes_are_told_apart() {
    let bytes = database(&format!(
        "CREATE TABLE t (v);
        INSERT INTO t VALUES (NULL), (''), ('NULL'), (x'000102'), (x''), (zeroblob(5000)), (9007199254740993), (1e300),
            (CAST(x'ff41' AS TEXT)), ('a\u{7f}b'), (printf('%.*c', {}, 'x'));",
        LONGEST + 1
    ));
    let table = rows(&bytes, 0, None, 0);
    let cells: Vec<_> = (0..table.row_count())
        .map(|row| table.cell(row, 0))
        .map(|cell| (cell.text, cell.said, cell.number))
        .collect();
    assert_eq!(
        cells,
        [
            ("NULL", true, false),
            ("", false, false),
            ("NULL", false, false),
            ("バイナリ 3 B", true, false),
            ("バイナリ 0 B", true, false),
            ("バイナリ 4.9 KB", true, false),
            ("9007199254740993", false, true),
            ("1e300", false, true),
            ("\u{fffd}A", false, false),
            ("ab", false, false),
            ("テキスト 256 KB", true, false),
        ]
    );
}

/// `bytes` as an app that writes to a `-wal` beside the file leaves them.
fn in_wal_mode(mut bytes: Vec<u8>) -> Vec<u8> {
    bytes[18..20].fill(2);
    bytes
}

#[test]
fn a_database_in_wal_mode_is_read_and_said_to_be_in_it() {
    let bytes = database("CREATE TABLE t (v); INSERT INTO t VALUES (7);");
    assert!(matches!(read(&bytes, 0), Contents::Tables { wal: false, .. }));
    let bytes = in_wal_mode(bytes);
    assert!(matches!(read(&bytes, 0), Contents::Tables { wal: true, .. }));
    assert_eq!(texts(&rows(&bytes, 0, None, 0), 0), ["7"]);
}

// Condition 7: with SQLCipher and the like, no byte of the file tells what it is.
#[test]
fn an_encrypted_database_is_refused() {
    let mut state = 1u32;
    let bytes: Vec<u8> = (0..8192)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect();
    assert_eq!(read(&bytes, 0), Contents::Refused(NOT_SQLITE.into()));
    assert_eq!(read(b"PK\x03\x04\x00\x00", 0), Contents::Refused(NOT_SQLITE.into()));
}

// Other programs name texts so too, as the zones of a DNS server are.
#[test]
fn a_text_by_the_name_of_a_database_is_read_as_one() {
    let zone = "$ORIGIN example.jp.\n@ IN SOA ns 管理者 1 2 3 4 5\n";
    assert_eq!(read(zone.as_bytes(), 0), Contents::Text(zone.into()));
    let long = "a".repeat(MAX_TEXT + 1);
    assert_eq!(read(long.as_bytes(), 0), Contents::Refused(NOT_SQLITE.into()));
}

#[test]
fn texts_are_in_the_order_of_their_letters_whatever_the_database_keeps_them_in() {
    for encoding in ["UTF-8", "UTF-16le", "UTF-16be"] {
        let bytes = database(&format!(
            "PRAGMA encoding = '{encoding}'; CREATE TABLE t (v);
            INSERT INTO t VALUES ('売上'), (''), ('上野'), ('あ'), ('a'), (10), (9);
            CREATE TABLE 売上 (v); CREATE TABLE 上野 (v); CREATE TABLE あ (v);"
        ));
        let told = tables(&bytes);
        let names: Vec<_> = told.iter().map(|table| table.name.as_str()).collect();
        assert_eq!(names, ["t", "あ", "上野", "売上"], "{encoding}");
        let table = rows(&bytes, 0, Sort::pressed(None, 0), 0);
        assert_eq!(
            texts(&table, 0),
            ["9", "10", "a", "あ", "上野", "売上", ""],
            "{encoding}"
        );
    }
}

// Anki has such tables, and their order is known to Anki alone. Each is in a database of its own: once SQLite is told of
// the order for one, it knows it for the others.
#[test]
fn a_table_in_an_order_of_the_app_s_own_is_read() {
    for encoding in ["UTF-8", "UTF-16le", "UTF-16be"] {
        let kept = |text: &str| -> Vec<u8> {
            match encoding {
                "UTF-16le" => text.encode_utf16().flat_map(u16::to_le_bytes).collect(),
                "UTF-16be" => text.encode_utf16().flat_map(u16::to_be_bytes).collect(),
                _ => text.into(),
            }
        };
        let of = |sql: &str| {
            let bytes = database(&format!("PRAGMA encoding = '{encoding}'; {sql}"));
            put_as(bytes, &kept("NOCASE"), &kept("UNICAS"))
        };
        let by = |column| Sort::pressed(None, column);

        let notes = of(
            "CREATE TABLE notes (id INTEGER PRIMARY KEY, name TEXT COLLATE NOCASE, changed INTEGER);
            CREATE INDEX by_name ON notes (name); INSERT INTO notes (name) VALUES ('b'), ('a');",
        );
        assert_eq!(tables(&notes)[0].rows, Some(2), "{encoding}");
        assert_eq!(texts(&rows(&notes, 0, None, 0), 1), ["b", "a"]);
        assert_eq!(texts(&rows(&notes, 0, by(0), 0), 1), ["b", "a"]);
        assert_eq!(texts(&rows(&notes, 0, by(1), 0), 1), ["a", "b"]);

        let tags = of(
            "CREATE TABLE tags (tag TEXT PRIMARY KEY COLLATE NOCASE, usn) WITHOUT ROWID;
            INSERT INTO tags VALUES ('b', 1), ('C', 2), ('a', 3);",
        );
        assert_eq!(tables(&tags)[0].rows, Some(3), "{encoding}");
        assert_eq!(texts(&rows(&tags, 0, None, 0), 0), ["a", "b", "C"]);
        assert_eq!(texts(&rows(&tags, 0, by(0), 0), 0), ["C", "a", "b"]);

        let made = of("CREATE TABLE made (v TEXT COLLATE NOCASE, is_x AS (v = 'X'));
            INSERT INTO made VALUES ('y'), ('X');");
        assert_eq!(texts(&rows(&made, 0, None, 0), 1), ["0", "1"], "{encoding}");
    }
}

// SQLite has these two for texts in UTF-8 alone, and asks for them of any other before it takes those.
#[test]
fn a_column_in_an_order_sqlite_has_is_compared_in_it_whatever_the_database_keeps_texts_in() {
    for encoding in ["UTF-8", "UTF-16le", "UTF-16be"] {
        let bytes = database(&format!(
            "PRAGMA encoding = '{encoding}';
            CREATE TABLE t (v TEXT COLLATE nocase, w TEXT COLLATE RTRIM, is_x AS (v = 'x'), is_a AS (w = 'a'));
            INSERT INTO t VALUES ('X', 'a  ');"
        ));
        let table = rows(&bytes, 0, None, 0);
        assert_eq!(texts(&table, 2), ["1"], "{encoding}");
        assert_eq!(texts(&table, 3), ["1"], "{encoding}");
    }
}

// As by `sqrt`, which the SQLite of other programs has, or of a text that is no JSON.
#[test]
fn a_column_that_cannot_be_made_of_the_others_leaves_them_to_be_read() {
    let bytes = database(
        "CREATE TABLE t (data, up AS (upper(data)), low AS (lower(data)));
        INSERT INTO t VALUES ('null'), ('No JSON');
        ALTER TABLE t ADD COLUMN name AS (json_extract(data, '$.name'));",
    );
    let bytes = put_as(bytes, b"upper", b"uppex");
    assert_eq!(tables(&bytes)[0].rows, Some(2));
    for (sort, data, low) in [
        (None, ["null", "No JSON"], ["null", "no json"]),
        (Sort::pressed(None, 2), ["No JSON", "null"], ["no json", "null"]),
    ] {
        let table = rows(&bytes, 0, sort, 0);
        assert_eq!(texts(&table, 0), data);
        assert_eq!(texts(&table, 2), low);
        for column in [1, 3] {
            assert_eq!(texts(&table, column), ["読み取れません"; 2]);
            assert!(table.cell(0, column).said);
        }
    }
}

// SQLite says of these names that there is no such column, where it is asked for them in SQL.
#[test]
fn a_column_made_of_the_others_is_read_whatever_its_name() {
    let bytes = database(r#"CREATE TABLE t (n, "true" AS (n > 1), zzzz AS (n + 1)); INSERT INTO t VALUES (1), (2);"#);
    let bytes = put_as(bytes, b"zzzz", b"\x96\xbc\x91O");
    for (sort, made) in [
        (None, [["0", "1"], ["2", "3"]]),
        (Sort::pressed(Sort::pressed(None, 1), 1), [["1", "0"], ["3", "2"]]),
    ] {
        let table = rows(&bytes, 0, sort, 0);
        assert_eq!([texts(&table, 1), texts(&table, 2)], made);
    }
}

// SQLite counts the rows by an index that is smaller than the table.
#[test]
fn a_broken_index_leaves_the_rows_to_be_read() {
    let mut bytes =
        database("CREATE TABLE t (v, w, x, y); CREATE INDEX by_v ON t (v); INSERT INTO t VALUES ('a', 1, 2, 3);");
    // The page after the schema's and the table's.
    bytes[8192..].fill(0xff);
    assert_eq!(tables(&bytes)[0].rows, Some(1));
    assert_eq!(texts(&rows(&bytes, 0, Sort::pressed(None, 0), 0), 0), ["a"]);
}

// Condition 8.
#[test]
fn a_broken_database_is_refused_and_one_broken_in_a_table_has_the_others() {
    let bytes = database(
        "CREATE TABLE a (v); INSERT INTO a VALUES ('fine');
        CREATE TABLE b (v);
        WITH RECURSIVE n (i) AS (VALUES (1) UNION ALL SELECT i + 1 FROM n WHERE i < 20000)
        INSERT INTO b SELECT 'line ' || i FROM n;",
    );
    for end in [HEADER.len(), 60, 100, bytes.len() / 2] {
        assert_eq!(read(&bytes[..end], 0), Contents::Refused(BROKEN.into()), "{end}");
    }
    let mut broken = bytes.clone();
    broken[100..4096].fill(0xff);
    assert_eq!(read(&broken, 0), Contents::Refused(BROKEN.into()));

    let mut broken = bytes;
    let middle = broken.len() / 2;
    broken[middle..middle + 40_960].fill(0xff);
    let told = tables(&broken);
    assert_eq!((told[0].rows, told[0].broken), (Some(1), false));
    assert_eq!(texts(&rows(&broken, 0, None, 0), 0), ["fine"]);
    // Those before the first that cannot be read.
    let count = told[1].rows.expect("some of them are read");
    assert!((9_000..11_000).contains(&count) && told[1].broken, "{:?}", told[1]);
    assert_eq!(rows(&broken, 1, None, 0).row_count(), PART);
    let last = rows(&broken, 1, None, count / PART);
    assert_eq!(last.row_count(), count % PART);
    assert_eq!(last.cell(count % PART - 1, 0).text, format!("line {count}"));
    // They are what is put in order.
    let up = Sort::pressed(None, 0);
    let first = rows(&broken, 1, up, 0);
    assert_eq!((first.row_count(), first.cell(0, 0).text), (PART, "line 1"));
    assert_eq!(rows(&broken, 1, up, count / PART).row_count(), count % PART);
    let asked = Ask {
        table: 1,
        sort: None,
        part: 19,
    };
    assert_eq!(read(&broken, asked.number()), Contents::Refused(UNREAD.into()));
}

// Of a tool that gave SQLite its names in Shift_JIS, as it keeps them as they are.
#[test]
fn a_name_that_is_no_utf_8_leaves_the_rest_of_the_database_to_be_read() {
    let mut bytes = database(
        "CREATE TABLE a (v); CREATE TABLE users (id, zzzz, v kkkk); INSERT INTO users VALUES (1, 'x', 'y'), (2, 'a', 'z');
        CREATE TABLE yyyy (v);",
    );
    for name in [b"zzzz", b"kkkk", b"yyyy"] {
        bytes = put_as(bytes, name, b"\x96\xbc\x91O");
    }
    let name = "\u{fffd}\u{fffd}\u{fffd}O";
    let told = tables(&bytes);
    let names: Vec<_> = told.iter().map(|table| (table.name.as_str(), table.rows)).collect();
    // By it, SQLite has no such table.
    assert_eq!(names, [("a", Some(0)), ("users", Some(2)), (name, None)]);
    let columns: Vec<_> = (told[1].columns.iter())
        .map(|column| (column.name.as_str(), column.kind.as_str()))
        .collect();
    assert_eq!(columns, [("id", ""), (name, ""), ("v", name)]);
    assert_eq!(texts(&rows(&bytes, 1, None, 0), 1), ["x", "a"]);
    // Nor such a column, but one is told by its place as well.
    assert_eq!(texts(&rows(&bytes, 1, Sort::pressed(None, 1), 0), 1), ["a", "x"]);
}

#[test]
fn the_rows_read_are_as_many_as_there_are_also_where_the_last_have_no_text() {
    let bytes = database(
        "CREATE TABLE t (v); INSERT INTO t VALUES ('a'), (''), (''); CREATE TABLE u (v); INSERT INTO u VALUES ('');",
    );
    assert_eq!(rows(&bytes, 0, None, 0).row_count(), 3);
    assert_eq!(rows(&bytes, 1, None, 0).row_count(), 1);
}

#[test]
fn a_database_nothing_is_written_in_has_no_tables() {
    let none = Contents::Tables {
        tables: Vec::new(),
        wal: false,
    };
    assert_eq!(read(b"", 0), none);
    assert_eq!(read(&database("CREATE TABLE a (v); DROP TABLE a;"), 0), none);
}
