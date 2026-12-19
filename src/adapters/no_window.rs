//! Stands in for the window where there is none: only a Mac can pair so far.

use phonepaste::Adding;
use tao::event_loop::EventLoopWindowTarget;

use super::view::Pressed;

pub(crate) enum Window {}

impl Window {
    pub(crate) fn open<T>(
        _target: &EventLoopWindowTarget<T>,
        _computer: String,
        _pressed: impl Fn(Pressed) + 'static,
    ) -> Option<Self> {
        None
    }

    pub(crate) const fn come_to_front(&self) {
        match *self {}
    }

    pub(crate) const fn is_ready(&mut self) {
        match *self {}
    }

    pub(crate) const fn show(&mut self, _adding: &Adding) {
        match *self {}
    }
}
