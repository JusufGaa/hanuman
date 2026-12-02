//! The App for the default feature: composes a tao app.

use crate::app::dependencies::tao_app::TaoApp;
use crate::app::RunConfig;

pub struct DefaultApp {
    tao_app: TaoApp,
}

impl Default for DefaultApp {
    fn default() -> Self {
        // tao 0.37.3 on regular targets, tao-win7 0.35.3 with the
        // `default-win7` flavor.
        let (major, minor, patch) = if cfg!(feature = "default-win7") {
            (0, 35, 3)
        } else {
            (0, 37, 3)
        };
        Self {
            tao_app: TaoApp::new(major, minor, patch),
        }
    }
}

impl crate::app::AppInternal for DefaultApp {
    fn is_winit(&self) -> bool {
        false
    }

    fn is_tao(&self) -> bool {
        true
    }

    #[inline]
    fn try_get_tao_app(&self) -> Option<&TaoApp> {
        Some(&self.tao_app)
    }
}

impl crate::app::App for DefaultApp {
    fn run(&mut self, config: RunConfig) {
        // The config must be set before the window is created so its
        // background color applies.
        self.tao_app.set_config(config);
        // Show one window, then enter the event loop.
        self.tao_app.create_window();
        self.tao_app.run()
    }

    fn r#use(&mut self) {}
}
