// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The numbers along the sides of a plot.

/// The steps between the numbers at the left, and those between the ones under it, by the power of ten.
pub const UP: &[f64] = &[1., 2., 3., 5., 10.];
pub const ACROSS: &[f64] = &[1., 2., 2.5, 5., 10.];

/// The most numbers of a side, whatever its range.
const MOST: usize = 24;

/// The first of `steps`, by the power of ten, that is not less than `least`.
pub fn step(least: f64, steps: &[f64]) -> f64 {
    if !(least.is_finite() && least > 0.) {
        return 1.;
    }
    let ten = 10f64.powf(least.log10().floor());
    let fits = steps.iter().map(|step| step * ten).find(|step| *step >= least * 0.99);
    fits.filter(|step| step.is_finite() && *step > 0.).unwrap_or(least)
}

/// The multiples of `step` from `low` to `high`, no more than [`MOST`].
pub fn between(low: f64, high: f64, step: f64) -> Vec<f64> {
    let first = (low / step - 1e-9).ceil();
    let last = (high / step + 1e-9).floor();
    if !(first.is_finite() && last.is_finite()) || last < first {
        return Vec::new();
    }
    // Multiples, not sums, so that 0.1 added over and over does not drift.
    let count = ((last - first) as usize).saturating_add(1).min(MOST);
    let numbers = (0..count).map(|i| tidy((first + i as f64) * step));
    numbers.filter(|n| n.is_finite()).collect()
}

/// `n` without the noise of its calculation: 0.30000000000000004 is 0.3.
pub fn tidy(n: f64) -> f64 {
    // Up to what whole numbers are exact to: a larger one has fewer figures behind its point to be noisy in.
    const EXACT: f64 = 9_007_199_254_740_992.;
    let mut ten = 1e9;
    while ten > 1. && (n * ten).abs() >= EXACT {
        ten /= 10.;
    }
    let rounded = (n * ten).round() / ten;
    // -0 is written "-0".
    if rounded.is_finite() { rounded + 0. } else { n }
}

/// `value` at one of the `step`s from `min` that a slider stops at, no further than `max`.
pub fn snap(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let snapped = if step > 0. {
        min + ((value - min) / step).round() * step
    } else {
        value
    };
    tidy(snapped.max(min).min(max))
}
