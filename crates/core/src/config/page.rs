// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] on the web: the page keeps the settings (`gashoHost.config` and `saveConfig`, docs/web-host.md), as the
//! JSON the file would hold. It is told in the order of the saves; what was told last is read back from here, as the
//! page may still be writing it.

use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

use super::Config;
use crate::i18n;
use crate::web_host;

thread_local! {
    /// What the page keeps, or is keeping: `None` until it was asked.
    static KEPT: RefCell<Option<Option<String>>> = const { RefCell::new(None) };
    /// Told why the page could not keep a [`save`].
    static UNSAVED: RefCell<Option<async_channel::Sender<String>>> = const { RefCell::new(None) };
}

/// Stands for the page's settings, which have no path: nothing reads it.
pub fn path() -> io::Result<PathBuf> {
    Ok(PathBuf::from(crate::edition::CONFIG_FILE))
}

/// The page has the settings of this app alone: there is nothing to start from a copy of.
pub fn inherit(_own: &Path) -> io::Result<bool> {
    Ok(false)
}

fn kept() -> io::Result<Option<String>> {
    if let Some(kept) = KEPT.with_borrow(Clone::clone) {
        return Ok(kept);
    }
    let kept = web_host::config().map_err(io::Error::other)?;
    KEPT.set(Some(kept.clone()));
    Ok(kept)
}

/// `None` when the page keeps none yet.
pub fn load(_path: &Path) -> io::Result<Option<Config>> {
    match kept()? {
        Some(json) => Ok(Some(serde_json::from_str(&json)?)),
        None => Ok(None),
    }
}

/// Hands `config` to the page. What the page could not keep is told to who asked with [`tell_unsaved`].
pub fn save(_path: &Path, config: &Config) -> io::Result<()> {
    let asked = keep(config)?;
    wasm_bindgen_futures::spawn_local(async move {
        if let Err(why) = asked.await {
            UNSAVED.with_borrow(|told| {
                if let Some(told) = told {
                    told.try_send(why).ok();
                }
            });
        }
    });
    Ok(())
}

/// Hands `config` to the page, and waits until it kept it.
pub async fn store(_path: &Path, config: &Config) -> io::Result<()> {
    let asked = keep(config)?;
    // A future of the page's is not `Send`: waited for in a task of its own.
    let (answer, answered) = async_channel::bounded(1);
    wasm_bindgen_futures::spawn_local(async move {
        answer.try_send(asked.await).ok();
    });
    match answered.recv().await {
        Ok(kept) => kept.map_err(io::Error::other),
        Err(_) => Err(io::Error::other(i18n::text("app-page-no-answer"))),
    }
}

/// Asks the page to keep `config`, which is read back from now on, unless the page fails and nothing was kept since.
fn keep(config: &Config) -> io::Result<impl Future<Output = Result<(), String>> + use<>> {
    let before = kept()?;
    let json = serde_json::to_string_pretty(config)?;
    KEPT.set(Some(Some(json.clone())));
    let asked = web_host::save_config(&json);
    Ok(async move {
        let kept = asked.await;
        if kept.is_err() {
            KEPT.with_borrow_mut(|now| {
                if now.as_ref().is_some_and(|now| now.as_ref() == Some(&json)) {
                    *now = Some(before);
                }
            });
        }
        kept
    })
}

/// Hands over why the page could not keep each [`save`] from now on.
pub fn tell_unsaved() -> async_channel::Receiver<String> {
    let (told, unsaved) = async_channel::unbounded();
    UNSAVED.set(Some(told));
    unsaved
}
