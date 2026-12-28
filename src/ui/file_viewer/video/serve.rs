// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The process that reads a video, started as the one that reads any other file (`reader.rs`): it goes on as long as the
//! app asks it for pictures and for the sound, and is told only how large the file is.

use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::file::{File, Pipe};
use super::messages::{Answer, Ask, Facts, Reason};
use super::movie::{self, BROKEN, Movie};
use super::picture::fitted;

/// Answers what `input` asks of the video of `size` bytes on `output`, until there is nothing more on it.
pub(in super::super) fn serve(
    size: u64,
    input: impl Read + Send + 'static,
    output: impl Write + Send + 'static,
) -> io::Result<()> {
    let pipe = Arc::new(Mutex::new(Pipe {
        input: Box::new(input),
        output: Box::new(output),
    }));
    let mut movie = match movie::open(File::new(pipe.clone(), size)) {
        Ok(movie) => movie,
        Err(why) => return held(&pipe).send(&Answer::Refused(why), &[]),
    };
    let (rate, mute) = match &movie.voice {
        Some(Ok(voice)) => (Some(voice.rate), None),
        Some(Err(why)) => (None, Some(why.clone())),
        None => (None, None),
    };
    let facts = Facts {
        length: movie.length,
        rate,
        mute,
    };
    held(&pipe).send(&Answer::Facts(facts), &[])?;
    loop {
        // Not held while it is answered: the file is read through it.
        let ask = held(&pipe).receive::<Ask>();
        let ask = match ask {
            Ok((ask, _)) => ask,
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
            Err(error) => return Err(error),
        };
        let (answer, bytes) = answer(&mut movie, ask).unwrap_or_else(|why| (Answer::Refused(why), Vec::new()));
        held(&pipe).send(&answer, &bytes)?;
    }
}

fn held(pipe: &Mutex<Pipe>) -> MutexGuard<'_, Pipe> {
    pipe.lock().unwrap_or_else(PoisonError::into_inner)
}

fn answer(movie: &mut Movie, ask: Ask) -> Result<(Answer, Vec<u8>), Reason> {
    match ask {
        Ask::Picture { go_to, late, within } => {
            let picture = match go_to {
                // One that shows nothing anywhere is broken.
                Some(at) => Some(movie.pictures.at(at)?.ok_or(BROKEN)?),
                None => movie.pictures.next(late)?,
            };
            Ok(match picture {
                Some(picture) => {
                    let look = movie.looks[movie.pictures.track_at(picture.at)];
                    let (shown, planes) = fitted(&picture, look.turn, look.pixel, within);
                    (Answer::Picture(shown), planes)
                }
                None => (Answer::Ended, Vec::new()),
            })
        }
        Ask::Sound(part) => match &mut movie.voice {
            Some(Ok(voice)) => Ok((Answer::Sound, voice.part(part))),
            _ => Err(BROKEN.into()),
        },
        Ask::Bytes => Err(BROKEN.into()),
    }
}
