//! The application stays alive while hidden. Launch Services sends Reopen
//! to this instance when the user opens Mechvibes in Finder or Spotlight.
use crate::libs::{window_bounds, window_manager::WINDOW_MANAGER};
use dioxus::desktop::{
    tao::{
        event::Event,
        platform::macos::{ActivationPolicy, EventLoopWindowTargetExtMacOS},
    },
    use_window, use_wry_event_handler,
};
use dioxus::prelude::*;

#[component]
pub fn WindowController() -> Element {
    let window = use_window();
    use_hook(|| {
        window_bounds::fit_window_to_monitor(
            &window,
            window_bounds::DEFAULT_WINDOW_SIZE,
            window_bounds::MIN_WINDOW_SIZE,
        );
    });

    let mut last_visible = None;
    use_wry_event_handler(move |event, target| {
        let reopen = matches!(event, Event::Reopen { .. });
        if reopen {
            WINDOW_MANAGER.set_visible(true);
        }
        let visible = *WINDOW_MANAGER.is_visible.lock().unwrap();
        if last_visible == Some(visible) && !reopen {
            return;
        }
        let first = last_visible.is_none();
        last_visible = Some(visible);
        if visible {
            target.set_activation_policy_at_runtime(ActivationPolicy::Regular);
            if !first || reopen {
                window.set_minimized(false);
                window.set_visible(true);
                window.set_focus();
            }
        } else {
            window.set_visible(false);
            target.set_activation_policy_at_runtime(ActivationPolicy::Accessory);
        }
    });
    rsx! {}
}
