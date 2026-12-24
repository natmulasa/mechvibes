//! Listen to physical key codes without translating text or tracking a mute chord.
//! One passive event tap works with the window focused, hidden or minimized.
use core_foundation::runloop::{CFRunLoop, kCFRunLoopCommonModes};
use core_graphics::event::{
    CGEventFlags as Flags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventType as Kind, EventField,
};
use crossbeam_channel::Sender;

fn key(code: i64) -> Option<&'static str> {
    // macOS virtual key codes (ANSI, ISO and extended keys).
    Some(match code {
        0 => "KeyA",
        1 => "KeyS",
        2 => "KeyD",
        3 => "KeyF",
        4 => "KeyH",
        5 => "KeyG",
        6 => "KeyZ",
        7 => "KeyX",
        8 => "KeyC",
        9 => "KeyV",
        10 => "IntlBackslash",
        11 => "KeyB",
        12 => "KeyQ",
        13 => "KeyW",
        14 => "KeyE",
        15 => "KeyR",
        16 => "KeyY",
        17 => "KeyT",
        18 => "Digit1",
        19 => "Digit2",
        20 => "Digit3",
        21 => "Digit4",
        22 => "Digit6",
        23 => "Digit5",
        24 => "Equal",
        25 => "Digit9",
        26 => "Digit7",
        27 => "Minus",
        28 => "Digit8",
        29 => "Digit0",
        30 => "BracketRight",
        31 => "KeyO",
        32 => "KeyU",
        33 => "BracketLeft",
        34 => "KeyI",
        35 => "KeyP",
        36 => "Enter",
        37 => "KeyL",
        38 => "KeyJ",
        39 => "Quote",
        40 => "KeyK",
        41 => "Semicolon",
        42 => "Backslash",
        43 => "Comma",
        44 => "Slash",
        45 => "KeyN",
        46 => "KeyM",
        47 => "Period",
        48 => "Tab",
        49 => "Space",
        50 => "Backquote",
        51 => "Backspace",
        53 => "Escape",
        54 => "MetaRight",
        55 => "MetaLeft",
        56 => "ShiftLeft",
        57 => "CapsLock",
        58 => "AltLeft",
        59 => "ControlLeft",
        60 => "ShiftRight",
        61 => "AltRight",
        62 => "ControlRight",
        63 => "Fn",
        65 => "NumpadDecimal",
        67 => "NumpadMultiply",
        69 => "NumpadAdd",
        71 => "NumLock",
        75 => "NumpadDivide",
        76 => "NumpadEnter",
        78 => "NumpadSubtract",
        81 => "NumpadEqual",
        82 => "Numpad0",
        83 => "Numpad1",
        84 => "Numpad2",
        85 => "Numpad3",
        86 => "Numpad4",
        87 => "Numpad5",
        88 => "Numpad6",
        89 => "Numpad7",
        91 => "Numpad8",
        92 => "Numpad9",
        96 => "F5",
        97 => "F6",
        98 => "F7",
        99 => "F3",
        100 => "F8",
        101 => "F9",
        103 => "F11",
        109 => "F10",
        111 => "F12",
        114 => "Insert",
        115 => "Home",
        116 => "PageUp",
        117 => "Delete",
        118 => "F4",
        119 => "End",
        120 => "F2",
        121 => "PageDown",
        122 => "F1",
        123 => "ArrowLeft",
        124 => "ArrowRight",
        125 => "ArrowDown",
        126 => "ArrowUp",
        _ => return None,
    })
}

fn keyboard_event(kind: Kind, code: i64, flags: Flags, repeat: bool) -> Option<String> {
    let down = match kind {
        Kind::KeyDown if !repeat => true,
        Kind::KeyUp => false,
        Kind::FlagsChanged => flags.contains(match code {
            54 | 55 => Flags::CGEventFlagCommand,
            56 | 60 => Flags::CGEventFlagShift,
            57 => Flags::CGEventFlagAlphaShift,
            58 | 61 => Flags::CGEventFlagAlternate,
            59 | 62 => Flags::CGEventFlagControl,
            63 => Flags::CGEventFlagSecondaryFn,
            _ => return None,
        }),
        _ => return None,
    };
    let k = key(code)?;
    Some(if down {
        k.to_owned()
    } else {
        format!("UP:{k}")
    })
}

fn mouse_event(kind: Kind, button: i64) -> Option<String> {
    let name = match button {
        0 => "MouseLeft",
        1 => "MouseRight",
        2 => "MouseMiddle",
        3 => "Mouse4",
        4 => "Mouse5",
        _ => return None,
    };
    match kind {
        Kind::LeftMouseDown | Kind::RightMouseDown | Kind::OtherMouseDown => Some(name.to_owned()),
        Kind::LeftMouseUp | Kind::RightMouseUp | Kind::OtherMouseUp => Some(format!("UP:{name}")),
        _ => None,
    }
}

pub fn start(keyboard: Sender<String>, mouse: Sender<String>, idle_hotkey: Sender<String>) {
    std::thread::spawn(move || {
        // Disconnected receivers are always ready in the engine's select loop.
        // Keep all channels open even while waiting for Input Monitoring access.
        let _keep_open = idle_hotkey;
        let tap = loop {
            let keyboard = keyboard.clone();
            let mouse = mouse.clone();
            let tap = CGEventTap::new(
                CGEventTapLocation::HID,
                CGEventTapPlacement::HeadInsertEventTap,
                CGEventTapOptions::ListenOnly,
                vec![
                    Kind::KeyDown,
                    Kind::KeyUp,
                    Kind::FlagsChanged,
                    Kind::LeftMouseDown,
                    Kind::LeftMouseUp,
                    Kind::RightMouseDown,
                    Kind::RightMouseUp,
                    Kind::OtherMouseDown,
                    Kind::OtherMouseUp,
                ],
                move |_, kind, event| {
                    match kind {
                        Kind::KeyDown | Kind::KeyUp | Kind::FlagsChanged => {
                            if let Some(message) = keyboard_event(
                                kind,
                                event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE),
                                event.get_flags(),
                                event
                                    .get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT)
                                    != 0,
                            ) {
                                let _ = keyboard.send(message);
                            }
                        }
                        Kind::TapDisabledByTimeout | Kind::TapDisabledByUserInput => {
                            CFRunLoop::get_current().stop()
                        }
                        _ => {
                            if let Some(message) = mouse_event(
                                kind,
                                event
                                    .get_integer_value_field(EventField::MOUSE_EVENT_BUTTON_NUMBER),
                            ) {
                                let _ = mouse.send(message);
                            }
                        }
                    }
                    None
                },
            );
            if let Ok(tap) = tap {
                break tap;
            }
            crate::always_eprint!("Mechvibes is waiting for Input Monitoring access.");
            std::thread::sleep(std::time::Duration::from_secs(10));
        };
        let source = tap
            .mach_port
            .create_runloop_source(0)
            .expect("macOS input source");
        // Core Foundation exposes this immutable system constant as an extern static.
        CFRunLoop::get_current().add_source(&source, unsafe { kCFRunLoopCommonModes });
        crate::always_print!("Mechvibes input listener ready");
        loop {
            tap.enable();
            CFRunLoop::run_current();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m_is_always_an_ordinary_key() {
        let ctrl = Flags::CGEventFlagControl;
        let option = Flags::CGEventFlagAlternate;
        for flags in [
            Flags::empty(),
            ctrl,
            option,
            ctrl | option,
            Flags::CGEventFlagShift,
        ] {
            assert_eq!(
                keyboard_event(Kind::KeyDown, 46, flags, false).as_deref(),
                Some("KeyM")
            );
            assert_eq!(
                keyboard_event(Kind::KeyUp, 46, flags, false).as_deref(),
                Some("UP:KeyM")
            );
            assert_eq!(keyboard_event(Kind::KeyDown, 46, flags, true), None);
            assert_eq!(
                keyboard_event(Kind::KeyDown, 0, flags, false).as_deref(),
                Some("KeyA")
            );
        }
    }

    #[test]
    fn mouse_events_have_independent_press_and_release_sounds() {
        assert_eq!(
            mouse_event(Kind::LeftMouseDown, 0).as_deref(),
            Some("MouseLeft")
        );
        assert_eq!(
            mouse_event(Kind::RightMouseUp, 1).as_deref(),
            Some("UP:MouseRight")
        );
    }
}
