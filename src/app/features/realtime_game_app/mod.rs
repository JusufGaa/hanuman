//! The App for the realtime-game feature: composes a winit app.

use crate::app::dependencies::winit_app::WinitApp;
use crate::app::RunConfig;

pub struct RealtimeGameApp {
    winit_app: WinitApp,
}

impl Default for RealtimeGameApp {
    fn default() -> Self {
        Self {
            winit_app: WinitApp::new(),
        }
    }
}

impl crate::app::AppInternal for RealtimeGameApp {}

impl crate::app::App for RealtimeGameApp {
    fn run(&mut self, config: RunConfig) {
        self.winit_app.run(config)
    }

    fn r#use(&mut self) {}
}
