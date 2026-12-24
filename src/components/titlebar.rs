use crate::libs::window_manager::WINDOW_MANAGER;
use crate::utils::constants::APP_NAME;
use crate::state::app::use_update_info;
use dioxus::desktop::use_window;
use dioxus::prelude::*;
use lucide_dioxus::{ Minus, X, EyeClosed, Download };

/// A custom title bar component that allows for window dragging and includes minimize/close buttons
#[component]
pub fn TitleBar() -> Element {
    let window = use_window();
    let window_drag = window.clone();
    let update_info = use_update_info().filter(|_| !cfg!(target_os = "macos"));

    // Get current version for display
    let current_version = crate::utils::constants::APP_VERSION;

    let start_drag = move |_| {
        window_drag.drag();
    };

    let hide_window = move |_| async move {
        // Hiding the native window keeps the webview and its focused element alive.
        #[cfg(target_os = "macos")]
        let _ = dioxus::document::eval(
            r#"
                const button = document.getElementById('hide-window');
                if (button) {
                    button.blur();
                    button.setAttribute('data-suppress-hover', '');
                    button.onpointermove = (event) => {
                        if (event.movementX === 0 && event.movementY === 0) return;
                        button.removeAttribute('data-suppress-hover');
                        button.onpointermove = null;
                    };
                }
                return null;
            "#,
        )
        .join::<()>()
        .await;
        WINDOW_MANAGER.hide();
        crate::always_print!("Window hidden");
    };

    // Function to close application
    let window_close = window.clone();
    let close = move |_| {
        window_close.close();
    };

    // Function to minimize application
    let window_minimize = window.clone();
    let minimize = move |_| {
        window_minimize.set_minimized(true);
    };
    rsx! {
      if cfg!(target_os = "macos") {
        style {
          "#hide-window:focus-visible {{ outline: 2px solid currentColor; outline-offset: 2px; }}
          #hide-window:hover:not([data-suppress-hover]) {{
            background-color: color-mix(in oklab, var(--color-neutral) 70%, transparent);
            color: var(--color-neutral-content);
          }}"
        }
      }
      div { class: "fixed inset-0 h-10 z-999 flex justify-between items-center select-none gap-0 bg-gradient-to-b from-base-300/70 to-transparent backdrop-blur-sm transition-all ",
      // Left side - app title and draggable area
        div {
          class: "flex items-center grow cursor-move px-3 py-2",
          onmousedown: start_drag,
          // App title
          span { class: "text-sm font-semibold text-base-content", "{APP_NAME}" }
          // Optional version badge
          if !cfg!(target_os = "macos") {
            span { class: "ml-2 text-xs bg-base-300 text-base-content/50 px-1.5 py-0.5 rounded",
              "v{current_version}"
            }
          }
        }


        // Right side - window controls
        div { class: "flex items-center space-x-2 px-3 py-2 pl-0",
          // Update notification (separate from draggable area)
          if let Some(update) = update_info.clone() {
            if update.update_available {
              div {
                class: "tooltip tooltip-bottom ml-2",
                "data-tip": "New version {update.latest_version} available!",
                button {
                  class: "btn btn-success btn-xs",
                  // Notification only: this routes to Settings, where the
                  // single install control lives. It deliberately no longer
                  // opens the raw .exe in a browser - that would bypass the
                  // SHA256 verification the in-app path performs, and on
                  // Linux/macOS there is no installable asset to open at all.
                  onclick: move |_| {
                    crate::libs::routes::navigate("/settings");
                  },
                  Download { class: "w-3 h-3" }
                  "{update.latest_version}"
                }
              }
            }
          }
          // Minimize to taskbar button
          div {
            class: "tooltip tooltip-bottom",
            "data-tip": "Minimize",
            button {
              class: "p-1.5 rounded-box hover:bg-neutral/70 text-base-content/70 hover:text-neutral-content transition-colors",
              "aria-label": "Minimize",
              onclick: minimize,
              Minus { class: "w-4 h-4" }
            }
          }
          // Minimize to tray button
          div {
            class: "tooltip tooltip-bottom",
            "data-tip": if cfg!(target_os = "macos") { "Hide" } else { "Hide to tray" },
            button {
              class: if cfg!(target_os = "macos") {
                "p-1.5 rounded-box text-base-content/70"
              } else {
                "p-1.5 rounded-box hover:bg-neutral/70 text-base-content/70 hover:text-neutral-content transition-colors"
              },
              id: "hide-window",
              "aria-label": "Hide",
              onmousedown: move |event| {
                  // A pointer click must not leave focus on a control that hides the window.
                  #[cfg(target_os = "macos")]
                  event.prevent_default();
                  #[cfg(not(target_os = "macos"))]
                  let _ = event;
              },
              onclick: hide_window,
              EyeClosed { class: "w-4 h-4" }
            }
          }
          // Close button
          div { class: "tooltip tooltip-bottom", "data-tip": "Quit",
            button {
              class: "p-1.5 rounded-box hover:bg-error text-base-content/70 hover:text-error-content transition-colors",
              "aria-label": "Quit",
              onclick: close,
              X { class: "w-4 h-4" }
            }
          }
        }
      }
    }
}
