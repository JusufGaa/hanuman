//! The app based on the winit stack.

use crate::app::RunConfig;

pub(crate) struct WinitApp;

impl WinitApp {
    /// Creates a winit app instance.
    pub(crate) fn new() -> Self {
        Self
    }

    /// Runs the winit app.
    pub(crate) fn run(&mut self, config: RunConfig) {
        let _ = config;
    }
}
