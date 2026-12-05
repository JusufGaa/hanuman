//! The app based on the winit stack.

use crate::app::RunConfig;
use crate::plugin::Plugin;

pub(crate) struct WinitApp {
    /// The registered plugins. The stub `run` neither starts an
    /// event loop nor invokes their per-frame hooks yet.
    plugins: Vec<Box<dyn Plugin>>,
}

impl WinitApp {
    /// Creates a winit app instance.
    pub(crate) fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }

    /// Takes ownership of a plugin: invokes its `setup` once and
    /// stores it. The per-frame hooks are not invoked yet — the
    /// `run` implementation is still a stub.
    pub(crate) fn use_plugin(&mut self, mut plugin: Box<dyn Plugin>) {
        plugin.setup();
        self.plugins.push(plugin);
    }

    /// Runs the winit app.
    pub(crate) fn run(&mut self, config: RunConfig) {
        let _ = config;
    }
}
