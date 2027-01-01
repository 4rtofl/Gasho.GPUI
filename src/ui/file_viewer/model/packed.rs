// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The numbers of a model in the JSON that the process that reads it answers with: their bytes, as one string of base64,
//! and not each written out.

use std::array::from_fn;

use gasho_gpui::attachment::base64_encode;
use gasho_gpui::file_text::decode_base64;
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serializer};

pub(super) trait Packed: Sized {
    const BYTES: usize;
    fn pack(&self, into: &mut Vec<u8>);
    /// Of [`Self::BYTES`] bytes.
    fn unpack(bytes: &[u8]) -> Self;
}

fn four(bytes: &[u8], at: usize) -> [u8; 4] {
    from_fn(|byte| bytes[at * 4 + byte])
}

impl<const N: usize> Packed for [f32; N] {
    const BYTES: usize = 4 * N;

    fn pack(&self, into: &mut Vec<u8>) {
        into.extend(self.iter().flat_map(|number| number.to_le_bytes()));
    }

    fn unpack(bytes: &[u8]) -> Self {
        from_fn(|at| f32::from_le_bytes(four(bytes, at)))
    }
}

impl<const N: usize> Packed for [u32; N] {
    const BYTES: usize = 4 * N;

    fn pack(&self, into: &mut Vec<u8>) {
        into.extend(self.iter().flat_map(|number| number.to_le_bytes()));
    }

    fn unpack(bytes: &[u8]) -> Self {
        from_fn(|at| u32::from_le_bytes(four(bytes, at)))
    }
}

impl Packed for [u8; 4] {
    const BYTES: usize = 4;

    fn pack(&self, into: &mut Vec<u8>) {
        into.extend(self);
    }

    fn unpack(bytes: &[u8]) -> Self {
        four(bytes, 0)
    }
}

pub(super) fn serialize<T: Packed, S: Serializer>(numbers: &[T], serializer: S) -> Result<S::Ok, S::Error> {
    let mut bytes = Vec::with_capacity(numbers.len() * T::BYTES);
    for number in numbers {
        number.pack(&mut bytes);
    }
    serializer.serialize_str(&base64_encode(&bytes))
}

pub(super) fn deserialize<'de, T: Packed, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<T>, D::Error> {
    // Tens of megabytes, not copied: base64 has nothing that JSON escapes.
    let text = <&str>::deserialize(deserializer)?;
    let bytes = decode_base64(text)
        .filter(|bytes| bytes.len().is_multiple_of(T::BYTES))
        .ok_or_else(|| D::Error::custom("not the numbers of a model"))?;
    Ok(bytes.chunks_exact(T::BYTES).map(T::unpack).collect())
}
