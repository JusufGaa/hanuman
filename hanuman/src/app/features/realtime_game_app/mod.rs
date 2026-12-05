//! The App for the realtime-game features: composes a winit app, or a
//! tao app on Linux/Android when WebView is enabled.

use crate::plugin::Plugin;

#[cfg(all(
    feature = "realtime-game-with-webview",
    any(target_os = "linux", target_os = "android")
))]
use crate::app::dependencies::tao_app::TaoApp;
#[cfg(not(all(
    feature = "realtime-game-with-webview",
    any(target_os = "linux", target_os = "android")
)))]
use crate::app::dependencies::winit_app::WinitApp;
use crate::app::RunConfig;

pub struct RealtimeGameApp {
    #[cfg(all(
        feature = "realtime-game-with-webview",
        any(target_os = "linux", target_os = "android")
    ))]
    tao_app: TaoApp,
    #[cfg(not(all(
        feature = "realtime-game-with-webview",
        any(target_os = "linux", target_os = "android")
    )))]
    winit_app: WinitApp,
}

impl Default for RealtimeGameApp {
    fn default() -> Self {
        Self {
            #[cfg(all(
                feature = "realtime-game-with-webview",
                any(target_os = "linux", target_os = "android")
            ))]
            tao_app: TaoApp::builder().build(),
            #[cfg(not(all(
                feature = "realtime-game-with-webview",
                any(target_os = "linux", target_os = "android")
            )))]
            winit_app: WinitApp::new(),
        }
    }
}

#[cfg(all(
    feature = "realtime-game-with-webview",
    any(target_os = "linux", target_os = "android")
))]
impl crate::app::AppInternal for RealtimeGameApp {
    #[inline]
    fn is_winit(&self) -> bool {
        false
    }

    #[inline]
    fn is_tao(&self) -> bool {
        true
    }

    #[inline]
    fn try_get_tao_app(&self) -> Option<&TaoApp> {
        Some(&self.tao_app)
    }
}

#[cfg(not(all(
    feature = "realtime-game-with-webview",
    any(target_os = "linux", target_os = "android")
)))]
impl crate::app::AppInternal for RealtimeGameApp {
    #[inline]
    fn is_winit(&self) -> bool {
        true
    }

    #[inline]
    fn is_tao(&self) -> bool {
        false
    }

    #[inline]
    fn try_get_winit_app(&self) -> Option<&WinitApp> {
        Some(&self.winit_app)
    }
}

impl crate::app::App for RealtimeGameApp {
    fn run(&mut self, config: RunConfig) {
        #[cfg(all(
            feature = "realtime-game-with-webview",
            any(target_os = "linux", target_os = "android")
        ))]
        {
            self.tao_app.run(config)
        }
        #[cfg(not(all(
            feature = "realtime-game-with-webview",
            any(target_os = "linux", target_os = "android")
        )))]
        {
            self.winit_app.run(config)
        }
    }

    fn r#use(&mut self, plugin: Box<dyn Plugin>) {
        #[cfg(all(
            feature = "realtime-game-with-webview",
            any(target_os = "linux", target_os = "android")
        ))]
        self.tao_app.use_plugin(plugin);
        #[cfg(not(all(
            feature = "realtime-game-with-webview",
            any(target_os = "linux", target_os = "android")
        )))]
        self.winit_app.use_plugin(plugin);
    }
}
