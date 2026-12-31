// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A SQLite database: its tables, and the rows of one of them, a part at a time (`grid/parts.rs`), in the order SQLite
//! puts all of them in. SQLite is given the bytes of the file, in the memory of the process that reads them
//! (`reader.rs`), and to read alone: it knows no path to write to, nor to make a `-wal` beside.

#[cfg(test)]
mod tests;

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::null_mut;

use gasho_gpui::file_text::format_bytes;
use gasho_gpui::i18n;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, Error, MAIN_DB, Row, ffi};
use serde::{Deserialize, Serialize};

use super::formats::{self, Contents, MAX_TEXT};
use super::sort::Sort;
use super::table::{PART, Table, TableBuilder};

// The ids of what is said ([`i18n::text`]).
const NOT_SQLITE: &str = "viewer-database-not-sqlite";
const BROKEN: &str = "viewer-database-broken";
/// Said of rows, under those that are read.
pub(super) const UNREAD: &str = "viewer-database-rows-unread";
/// Said in the cells of a column that [`unmade`] tells.
const UNMADE: &str = "viewer-database-cell-unread";

/// What every database starts with, one that is encrypted aside.
const HEADER: &[u8] = b"SQLite format 3\0";
/// The most memory SQLite may hold, whose own the limit of the process (`memory.rs`) does not count: 512 MiB.
const MAX_MEMORY: usize = 512 * 1024 * 1024;
/// The longest text shown, in bytes: of a longer one, its size is said.
const LONGEST: usize = 256 * 1024;
/// The order of texts by their letters, as SQL names it.
const LETTERS: &str = "gasho_letters";
/// The most tables shown.
const MAX_TABLES: usize = 1 << 16;
/// More than the orders the rows of a table can be in: it has 32,767 columns at most, each of them up and down.
const ORDERS: usize = 1 << 16;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct DatabaseTable {
    pub(super) name: String,
    /// How many it has, unless none can be read.
    pub(super) rows: Option<usize>,
    /// Some cannot be read: `rows` are those before the first of them, and there may be more after it.
    #[serde(default)]
    pub(super) broken: bool,
    pub(super) columns: Vec<Column>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Column {
    pub(super) name: String,
    /// Its type, as the table was made with: often none.
    pub(super) kind: String,
}

/// The rows asked for of a database: the part `part` of those of the table `table`, put in the order of `sort`. The
/// number what reads it (`Reads::Whole`) takes tells it, and 0 asks for the tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Ask {
    pub(super) table: usize,
    pub(super) sort: Option<Sort>,
    pub(super) part: usize,
}

impl Ask {
    pub(super) fn number(self) -> usize {
        let order = self
            .sort
            .map_or(0, |sort| 1 + 2 * sort.column + usize::from(sort.descending));
        1 + self.table + MAX_TABLES * (order + ORDERS * self.part)
    }

    fn of(number: usize) -> Option<Self> {
        let number = number.checked_sub(1)?;
        let order = number / MAX_TABLES % ORDERS;
        Some(Self {
            table: number % MAX_TABLES,
            sort: order.checked_sub(1).map(|order| Sort {
                column: order / 2,
                descending: order % 2 == 1,
            }),
            part: number / MAX_TABLES / ORDERS,
        })
    }
}

pub(super) fn read(mut bytes: Vec<u8>, part: usize) -> Contents {
    if bytes.is_empty() {
        // As SQLite makes the file, before anything is written in it.
        return Contents::Tables {
            tables: Vec::new(),
            wal: false,
        };
    }
    if !bytes.starts_with(HEADER) {
        // Files of other programs go by the same names, and some are texts.
        return match (bytes.len() <= MAX_TEXT).then(|| formats::text(bytes)) {
            Some(Contents::Text(text)) => Contents::Text(text),
            _ => Contents::Refused(NOT_SQLITE.into()),
        };
    }
    let Some(versions) = bytes.get_mut(18..20) else {
        return Contents::Refused(BROKEN.into());
    };
    // SQLite opens no database in WAL mode from its bytes, unless its header says that it is in the other one: what
    // the app has not moved into the file yet is not there to be read either way.
    let wal = versions.contains(&2);
    if wal {
        versions.fill(1);
    }
    let db = open(&bytes);
    drop(bytes);
    match Ask::of(part) {
        None => match db.and_then(|db| tables(&db)) {
            Ok(tables) => Contents::Tables { tables, wal },
            Err(_) => Contents::Refused(BROKEN.into()),
        },
        Some(ask) => match db.and_then(|db| rows(&db, ask)) {
            Ok(table) => Contents::Rows(table),
            Err(_) => Contents::Refused(UNREAD.into()),
        },
    }
}

fn open(bytes: &[u8]) -> rusqlite::Result<Connection> {
    let mut db = Connection::open_in_memory()?;
    // Rows put in order are kept in memory, rather than in a file of their own. The rest is what SQLite tells to set
    // for a file of someone else's (https://www.sqlite.org/security.html).
    db.execute_batch(&format!(
        "PRAGMA hard_heap_limit = {MAX_MEMORY};
        PRAGMA temp_store = MEMORY;
        PRAGMA trusted_schema = OFF;
        PRAGMA cell_size_check = ON;"
    ))?;
    know_orders(&db)?;
    db.deserialize_read_exact(MAIN_DB, bytes, bytes.len(), true)?;
    Ok(db)
}

/// Has `db` put texts in order by their letters in each order SQLite does not know: [`LETTERS`], and those that only the
/// app the database is of knows. SQLite asks for one also where it puts nothing in it, as to read a table that is kept
/// in it. rusqlite's own `collation_needed` answers it for the databases in UTF-8 alone.
fn know_orders(db: &Connection) -> rusqlite::Result<()> {
    unsafe extern "C" fn asked(_: *mut c_void, db: *mut ffi::sqlite3, _: c_int, name: *const c_char) {
        // SAFETY: SQLite gives the connection that asks, and a name with its end, both there until this returns.
        let (db, name) = unsafe { (Connection::from_handle(db), CStr::from_ptr(name)) };
        // Its own, which it has for UTF-8 alone: left without an answer, it takes these for the other encodings too.
        let is = |own: &str| name.to_bytes().eq_ignore_ascii_case(own.as_bytes());
        if is("NOCASE") || is("RTRIM") {
            return;
        }
        // Where it fails, SQLite does not know the order, and says so of what is read in it.
        let _ = db.and_then(|db| db.create_collation(name, |one, other| one.cmp(other)));
    }
    // SAFETY: the connection is open, and `asked` is given nothing of this one's to keep.
    match unsafe { ffi::sqlite3_collation_needed(db.handle(), null_mut(), Some(asked)) } {
        ffi::SQLITE_OK => Ok(()),
        code => Err(Error::SqliteFailure(ffi::Error::new(code), None)),
    }
}

/// The names of the tables, in their order: neither those SQLite and its searches keep for themselves, nor the views,
/// which would run the SQL they are made of.
fn names(db: &Connection) -> rusqlite::Result<Vec<String>> {
    // Not of the function `pragma_table_list`: a table of the database may have its name.
    let mut statement = db.prepare("PRAGMA main.table_list")?;
    let mut listed = statement.query([])?;
    let mut names = Vec::new();
    while let Some(row) = listed.next()? {
        let (name, kind) = (name_at(row, 1)?, name_at(row, 2)?);
        let shown = match kind.as_str() {
            "table" | "virtual" => !name.starts_with("sqlite_"),
            "shadow" => !is_kept_by_a_search(db, &name),
            _ => false,
        };
        if shown {
            names.push(name);
        }
    }
    names.sort();
    names.truncate(MAX_TABLES);
    Ok(names)
}

/// Whether a search keeps the table `name` for itself. SQLite tells it by its name alone, which one of the app's own may
/// have, as the table `docs_content` that the search `docs` is over: its second column is another.
fn is_kept_by_a_search(db: &Connection, name: &str) -> bool {
    let Some((search, kept)) = name.rsplit_once('_') else {
        return false;
    };
    // One that cannot be read here, as made with a tokenizer of the app's own, has its texts in these alone.
    if columns(db, search).is_err() {
        return false;
    }
    let columns = columns(db, name).unwrap_or_default();
    let second = columns.get(1).map_or("", |(column, _)| column.name.as_str());
    match kept.to_ascii_lowercase().as_str() {
        "content" => (second.strip_prefix('c')).is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit())),
        "docsize" => ["sz", "size"].contains(&second),
        "stat" => second == "value",
        _ => true,
    }
}

/// The name at `column` of `row`, as far as it is UTF-8: SQLite keeps any other as it was given.
fn name_at(row: &Row<'_>, column: usize) -> rusqlite::Result<String> {
    Ok(String::from_utf8_lossy(row.get_ref(column)?.as_bytes()?).into_owned())
}

/// The columns `SELECT *` answers of a table, in their order, and whether each is made of the others as it is read.
fn columns(db: &Connection, table: &str) -> rusqlite::Result<Vec<(Column, bool)>> {
    let mut statement = db.prepare(&format!("PRAGMA main.table_xinfo({})", quoted(table)))?;
    let mut told = statement.query([])?;
    let mut columns = Vec::new();
    while let Some(row) = told.next()? {
        let column = Column {
            name: name_at(row, 1)?,
            kind: name_at(row, 2)?,
        };
        // As SQLite tells it: 1 is one that a virtual table hides, and 2 one that is made.
        let hidden: i64 = row.get(6)?;
        if hidden != 1 {
            columns.push((column, hidden == 2));
        }
    }
    Ok(columns)
}

fn tables(db: &Connection) -> rusqlite::Result<Vec<DatabaseTable>> {
    let tables = names(db)?.into_iter().map(|name| {
        // One that is broken leaves the others as they are.
        let (rows, broken) = count(db, &name);
        let columns = columns(db, &name).unwrap_or_default();
        DatabaseTable {
            rows,
            broken,
            columns: columns.into_iter().map(|(column, _)| column).collect(),
            name,
        }
    });
    Ok(tables.collect())
}

/// How many rows the table `name` has ([`DatabaseTable::rows`]), and whether it is broken. Without an index, as they
/// are read: one may be broken itself.
fn count(db: &Connection, name: &str) -> (Option<usize>, bool) {
    let from = format!("FROM {} NOT INDEXED", quoted(name));
    let counted: rusqlite::Result<i64> = db.query_row(&format!("SELECT count(*) {from}"), [], |row| row.get(0));
    if let Ok(rows) = counted {
        return (usize::try_from(rows).ok(), false);
    }
    match before_broken(db, &format!("SELECT 1 {from}")) {
        Ok(rows) if rows > 0 => (Some(rows), true),
        _ => (None, false),
    }
}

/// How many rows `select` answers before the first that cannot be read.
fn before_broken(db: &Connection, select: &str) -> rusqlite::Result<usize> {
    let mut statement = db.prepare(select)?;
    let mut rows = statement.query([])?;
    let mut count = 0;
    while let Ok(Some(_)) = rows.next() {
        count += 1;
    }
    Ok(count)
}

fn rows(db: &Connection, ask: Ask) -> rusqlite::Result<Table> {
    let name = names(db)?
        .into_iter()
        .nth(ask.table)
        .ok_or(Error::QueryReturnedNoRows)?;
    // Without an index, the rows come in the table's own order, and those alike in a column stay in it. It is told from
    // `unordered` by its database.
    let from = format!("FROM main.{} NOT INDEXED", quoted(&name));
    let told = columns(db, &name).unwrap_or_default();
    // All the rows are read to be put in order.
    let read = match ask.sort {
        Some(_) => from.clone(),
        None => format!("{from} LIMIT {PART} OFFSET {}", ask.part.saturating_mul(PART)),
    };
    let unmade = unmade(db, &told, &read);
    let part_of = |select: &str| part_of(db, select, ask.part, &unmade);
    let all = if unmade.is_empty() {
        format!("SELECT * {from}")
    } else {
        let list = told.iter().enumerate().map(|(place, (column, _))| {
            if unmade.contains(&place) {
                "NULL".to_owned()
            } else {
                quoted(&column.name)
            }
        });
        format!("SELECT {} {from}", list.collect::<Vec<_>>().join(", "))
    };
    let Some(sort) = ask.sort else {
        return part_of(&all);
    };
    // The columns go by their places: SQL has no way to say a name that is no UTF-8.
    let columns: Vec<_> = (0..db.prepare(&all)?.column_count()).map(column).collect();
    let (columns, order) = (columns.join(", "), order(db, sort)?);
    let ordered = |all: &str| format!("WITH unordered ({columns}) AS ({all}) SELECT * FROM unordered{order}");
    part_of(&ordered(&all)).or_else(|error| {
        // Of a broken table, those that can be read are put in order: SQLite reads all of them before it answers one.
        match before_broken(db, &all)? {
            0 => Err(error),
            rows => part_of(&ordered(&format!("{all} LIMIT {rows}"))),
        }
    })
}

/// The places of those among `columns` that are made of the others, and cannot be in the rows `from` tells: by a
/// function SQLite does not have here, or of a value it is not for, as a text that is no JSON. `SELECT *` answers none
/// of the others then: of a table it reads, there are none.
fn unmade(db: &Connection, columns: &[(Column, bool)], from: &str) -> Vec<usize> {
    let cannot_be = |listed: &str| {
        let read = db
            .prepare(&format!("SELECT {listed} {from}"))
            .and_then(|mut statement| {
                let mut rows = statement.query([])?;
                while rows.next()?.is_some() {}
                Ok(())
            });
        match read {
            // A table that is broken is told by another.
            Err(Error::SqliteFailure(error, _) | Error::SqlInputError { error, .. }) => {
                error.extended_code.get() == ffi::SQLITE_ERROR
            }
            _ => false,
        }
    };
    if !columns.iter().any(|(_, made)| *made) || !cannot_be("*") {
        return Vec::new();
    }
    let unmade = (columns.iter().enumerate()).filter(|(_, (column, made))| *made && cannot_be(&quoted(&column.name)));
    unmade.map(|(place, _)| place).collect()
}

/// What the column at `place` goes by in [`order`].
fn column(place: usize) -> String {
    format!("c{place}")
}

/// The part `part` of the rows `select` answers, whose columns at the places `unmade` are said to be so.
fn part_of(db: &Connection, select: &str, part: usize, unmade: &[usize]) -> rusqlite::Result<Table> {
    let mut statement = db.prepare(&format!("{select} LIMIT ?1 OFFSET ?2"))?;
    let columns = statement.column_count();
    let mut rows = statement.query([PART as i64, part.saturating_mul(PART) as i64])?;
    let mut table = TableBuilder::under_heading();
    let mut at = 0;
    'rows: loop {
        let row = match rows.next() {
            Ok(Some(row)) => row,
            Ok(None) => break,
            // Those before one that is broken are there to be shown.
            Err(_) if at > 0 => break,
            Err(error) => return Err(error),
        };
        for column in 0..columns {
            let fits = if unmade.contains(&column) {
                table.say(at, column, &i18n::text(UNMADE))
            } else {
                put(&mut table, at, column, row.get_ref(column)?)
            };
            if !fits {
                break 'rows;
            }
        }
        at += 1;
    }
    Ok(table.done().with_rows(at))
}

/// The order of `sort.rs`: numbers, then texts by their letters, up or down, and what has no text last either way.
fn order(db: &Connection, sort: Sort) -> rusqlite::Result<String> {
    let name = column(sort.column);
    // SQLite's own order is by the bytes the database keeps a text in: in UTF-16, that is not by its letters.
    let encoding: String = db.query_row("PRAGMA encoding", [], |row| row.get(0))?;
    let letters = if encoding == "UTF-8" { "BINARY" } else { LETTERS };
    let direction = if sort.descending { " DESC" } else { "" };
    Ok(format!(
        " ORDER BY CASE WHEN {name} IS NULL THEN 2 WHEN {name} = '' COLLATE BINARY THEN 1 ELSE 0 END, \
         {name} COLLATE {letters}{direction}"
    ))
}

/// `name` as SQL names a table.
fn quoted(name: &str) -> String {
    format!("`{}`", name.replace('`', "``"))
}

fn put(table: &mut TableBuilder, row: usize, column: usize, value: ValueRef<'_>) -> bool {
    match value {
        ValueRef::Null => table.say(row, column, "NULL"),
        ValueRef::Integer(number) => table.put(row, column, &number.to_string(), true),
        // With its point, as SQLite shows one: 1.0.
        ValueRef::Real(number) => table.put(row, column, &format!("{number:?}"), true),
        ValueRef::Text(text) if text.len() > LONGEST => {
            let size = [("size", format_bytes(text.len() as u64).into())];
            table.say(row, column, &i18n::text_with("viewer-database-cell-text", size))
        }
        ValueRef::Text(text) => table.put(row, column, &String::from_utf8_lossy(text), false),
        ValueRef::Blob(bytes) => {
            let size = [("size", format_bytes(bytes.len() as u64).into())];
            table.say(row, column, &i18n::text_with("viewer-database-cell-binary", size))
        }
    }
}
