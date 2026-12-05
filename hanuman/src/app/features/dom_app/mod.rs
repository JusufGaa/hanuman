//! The App for the dom feature: composes a tao app.

use crate::app::dependencies::tao_app::TaoApp;
use crate::app::RunConfig;
use crate::plugin::Plugin;

pub struct DOMApp {
    tao_app: TaoApp,
}

impl Default for DOMApp {
    fn default() -> Self {
        // The tao version (0.37.3, or 0.35.3 for the `dom-win7`
        // flavor) is fixed inside the builder by the compiled flavor.
        Self {
            tao_app: TaoApp::builder().build(),
        }
    }
}

impl crate::app::AppInternal for DOMApp {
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

impl crate::app::App for DOMApp {
    fn run(&mut self, config: RunConfig) {
        // The configuration is fixed by run: applied before the first
        // window is created, then never changed again.
        self.tao_app.run(config)
    }

    fn r#use(&mut self, plugin: Box<dyn Plugin>) {
        self.tao_app.use_plugin(plugin)
    }
}
