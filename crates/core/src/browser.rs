// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The IntegratedBrowser (4rtofl/Gasho.Epic#1554): which frames of a view on a session's browser to draw, and where a place
//! of the panel is in the page. Its messages are gasho-gpui-protocol's. Gasho Canary's alone (docs/canary.md).

pub mod address;
pub mod comments;
pub mod console;
pub mod cursor;
pub mod input;
pub mod recent;
pub mod shot;

pub use gasho_gpui_protocol::browser::*;

/// The sides of the page that can be asked for, in CSS px.
const SIDES: std::ops::RangeInclusive<f32> = 100.0..=4096.0;
/// How fine a frame can be asked for.
const SCALES: std::ops::RangeInclusive<f32> = 1.0..=4.0;
/// What is left around a page as wide as a device.
pub const DEVICE_MARGIN: f32 = 12.;

/// Whether the addresses are of the same page: but for what follows `#`.
pub fn same_page(a: &str, b: &str) -> bool {
    a.split('#').next() == b.split('#').next()
}

/// Whether a line ends at it, but "\n" and "\r".
fn breaks_a_line(c: char) -> bool {
    matches!(c, '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Which frames are drawn: those of the tab shown, each newer than the one before.
#[derive(Debug, Default)]
pub struct Frames {
    newest: u64,
}

impl Frames {
    /// Whether the frame `seq` of `tab` is to be drawn, while `shown` is the tab the view shows.
    pub fn take(&mut self, seq: u64, tab: &str, shown: Option<&str>) -> bool {
        let taken = shown == Some(tab) && seq > self.newest;
        if taken {
            self.newest = seq;
        }
        taken
    }
}

/// How wide the page is laid out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PageWidth {
    /// As wide as the panel.
    #[default]
    Panel,
    Tablet,
    Phone,
}

impl PageWidth {
    pub const ALL: [Self; 3] = [Self::Panel, Self::Tablet, Self::Phone];

    /// The device's width, in CSS px.
    pub fn device(self) -> Option<f32> {
        match self {
            Self::Panel => None,
            Self::Tablet => Some(768.),
            Self::Phone => Some(390.),
        }
    }
}

/// The page asked for: its size in CSS px, and how many pixels of the image a CSS px is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width: u32,
    pub height: u32,
    pub scale: f32,
}

impl PageSize {
    /// The page asked for in a place `area` large (width, height) of a window `scale` fine: one image pixel for each of
    /// the screen's, a device's width shrunk to fit.
    pub fn of((width, height): (f32, f32), page: PageWidth, scale: f32) -> Self {
        let (width, height, shrunk) = match page.device() {
            None => (width, height, 1.),
            Some(device) => {
                let shrunk = ((width - DEVICE_MARGIN * 2.) / device).clamp(0.1, 1.);
                (device, (height - DEVICE_MARGIN * 2.) / shrunk, shrunk)
            }
        };
        let side = |side: f32| side.floor().clamp(*SIDES.start(), *SIDES.end()) as u32;
        Self {
            width: side(width),
            height: side(height),
            scale: (scale * shrunk).clamp(*SCALES.start(), *SCALES.end()),
        }
    }
}

/// Where the page is drawn in the window, and its size in its own coordinates: every place told to gasho-daemon, and
/// every place it tells, goes through here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSpace {
    /// The top left of the page in the window.
    pub origin: (f32, f32),
    /// The page's size in the window.
    pub size: (f32, f32),
    /// The page's size in CSS px: of the frame drawn, not of the one asked for.
    pub css: (f32, f32),
}

impl PageSpace {
    /// A page of `css` in the place at `origin`, `area` large: at its own size, or shrunk to fit, at the top in the
    /// middle.
    pub fn fit(origin: (f32, f32), area: (f32, f32), css: (f32, f32)) -> Option<Self> {
        if !(css.0 > 0. && css.1 > 0. && area.0 > 0. && area.1 > 0.) {
            return None;
        }
        let k = (area.0 / css.0).min(area.1 / css.1).min(1.);
        let size = (css.0 * k, css.1 * k);
        Some(Self {
            origin: (origin.0 + ((area.0 - size.0) / 2.).max(0.), origin.1),
            size,
            css,
        })
    }

    /// The place `at` of the window, in the page.
    pub fn to_page(&self, at: (f32, f32)) -> (f32, f32) {
        self.by_page((at.0 - self.origin.0, at.1 - self.origin.1))
    }

    /// The distance `by` of the window, in the page.
    pub fn by_page(&self, by: (f32, f32)) -> (f32, f32) {
        (by.0 / self.size.0 * self.css.0, by.1 / self.size.1 * self.css.1)
    }

    /// The place `at` of the page, in the window.
    pub fn to_window(&self, at: (f32, f32)) -> (f32, f32) {
        (
            self.origin.0 + at.0 / self.css.0 * self.size.0,
            self.origin.1 + at.1 / self.css.1 * self.size.1,
        )
    }

    /// The rectangle `rect` of the page, in the window.
    pub fn rect_to_window(&self, rect: Rect) -> Rect {
        let (x, y) = self.to_window((rect.x, rect.y));
        Rect {
            x,
            y,
            width: rect.width / self.css.0 * self.size.0,
            height: rect.height / self.css.1 * self.size.1,
        }
    }

    /// Whether the place `at` of the window is in the page.
    pub fn holds(&self, at: (f32, f32)) -> bool {
        let (x, y) = (at.0 - self.origin.0, at.1 - self.origin.1);
        (0. ..self.size.0).contains(&x) && (0. ..self.size.1).contains(&y)
    }
}
