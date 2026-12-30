// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the models cost on their makers' APIs, for the weight of one beside another as a default is picked
//! (4rtofl/Gasho.Epic#1143). Kept by hand: read again from the makers' tables as they change them.

use gasho_gpui::i18n;

/// What a model costs on its maker's API, in US dollars for a million tokens, as its maker's table writes it: without a
/// discount, and of a short prompt where a long one costs more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Price {
    input: &'static str,
    output: &'static str,
}

impl Price {
    /// What `model` costs, by the ID its maker's API knows it by: none for one not in the makers' tables, as an alias
    /// ("opus"), whose model is not known, or a model of a plan alone.
    pub(super) fn of(model: &str) -> Option<Self> {
        PRICES
            .iter()
            .find(|(id, ..)| *id == model)
            .map(|&(_, input, output)| Self { input, output })
    }

    /// As a row of the models says it.
    pub(super) fn words(self) -> String {
        i18n::text_with(
            "settings-defaults-price",
            [
                ("input", i18n::decimal(self.input).into()),
                ("output", i18n::decimal(self.output).into()),
            ],
        )
    }
}

/// The models' IDs, and what they cost for a million tokens of input and of output, read on 2026-12-25 from
/// <https://platform.claude.com/docs/en/about-claude/pricing>, <https://developers.openai.com/api/docs/pricing> and
/// <https://ai.google.dev/gemini-api/docs/pricing>.
const PRICES: &[(&str, &str, &str)] = &[
    ("claude-fable-5-2", "8", "40"),
    ("claude-fable-5-1", "10", "50"),
    ("claude-fable-5", "10", "50"),
    ("claude-mythos-5-2", "8", "40"),
    ("claude-mythos-5-1", "10", "50"),
    ("claude-opus-5-6", "4", "20"),
    ("claude-opus-5-5", "4", "20"),
    ("claude-opus-5", "5", "25"),
    ("claude-opus-4-8", "5", "25"),
    ("claude-opus-4-7", "5", "25"),
    ("claude-opus-4-6", "5", "25"),
    ("claude-sonnet-5-6", "2", "10"),
    ("claude-sonnet-5-5", "2", "10"),
    ("claude-sonnet-5", "2", "10"),
    ("claude-haiku-5-5", "0.10", "0.50"),
    ("claude-haiku-4-5-20251001", "1", "5"),
    ("gpt-6.3-astra", "8", "40"),
    ("gpt-6.2-astra", "8", "40"),
    ("gpt-6-astra", "10", "50"),
    ("gpt-6.2-sol", "2", "10"),
    ("gpt-6.1-sol", "2", "10"),
    ("gpt-6-sol", "2", "10"),
    ("gpt-6.1-terra", "1", "5"),
    ("gpt-6-luna", "0.10", "0.50"),
    ("gpt-5.6-sol", "5", "30"),
    ("gpt-5.6-terra", "2", "12"),
    ("gpt-5.6-luna", "0.20", "1.20"),
    ("gpt-5.5", "5", "30"),
    ("gpt-5.3-codex", "1.75", "14"),
    ("gemini-4-carbon", "4", "20"),
    ("gemini-4-neon", "3", "15"),
    ("gemini-4-hydrogen", "1.50", "7.50"),
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn a_model_s_price_is_said_as_its_maker_s_table_has_it() {
        let said = |id| Price::of(id).map(Price::words);
        assert_eq!(said("claude-opus-5-6").as_deref(), Some("入力 $4・出力 $20"));
        assert_eq!(said("claude-haiku-5-5").as_deref(), Some("入力 $0.10・出力 $0.50"));
        assert_eq!(said("gpt-6.2-sol").as_deref(), Some("入力 $2・出力 $10"));
        assert_eq!(said("gemini-4-hydrogen").as_deref(), Some("入力 $1.50・出力 $7.50"));
    }

    #[test]
    fn what_no_table_has_has_no_price() {
        for model in [
            "opus",
            "claude-opus",
            "gpt-6.2",
            "gemini-pro-orchestrator",
            "qwen3-coder",
            "",
        ] {
            assert_eq!(Price::of(model), None, "{model}");
        }
    }

    #[test]
    fn each_model_has_one_price_that_costs_more_out_than_in() {
        let ids: HashSet<&str> = PRICES.iter().map(|(id, ..)| *id).collect();
        assert_eq!(ids.len(), PRICES.len());
        for (id, input, output) in PRICES {
            let (input, output): (f64, f64) = (input.parse().unwrap(), output.parse().unwrap());
            assert!(0. < input && input < output, "{id}");
        }
    }
}
