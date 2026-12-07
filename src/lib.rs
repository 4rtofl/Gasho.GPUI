//! Gasho's native app. It talks to gasho-hub as the screens do (`/api/`, `/ws/client`, a device's token from pairing),
//! never to gasho-daemon (4rtofl/Gasho.GPUI#1).

pub mod hub;
