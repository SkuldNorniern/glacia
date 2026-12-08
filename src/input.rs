//! aurea keys into vanta's key events. vanta picks the bytes: legacy
//! xterm, modifyOtherKeys or the kitty protocol, whatever the app asked for.
//! typed text comes through `TextInput` instead, so ime text (korean) is
//! never a key.

use aurea::{KeyCode, Modifiers};
use vanta::keys::{Action, Key, KeyEvent, ModifierKey, Mods};

use crate::unicode::{compose_hangul_jamo, is_hangul_jamo};

/// the event for `key`, or none when the key only types text (that comes
/// as `TextInput`) or is not a key a terminal sends.
pub fn key_event(key: KeyCode, mods: Modifiers, pressed: bool) -> Option<KeyEvent<'static>> {
    let key = vanta_key(key)?;
    let held = Mods {
        shift: mods.shift,
        alt: mods.alt,
        ctrl: mods.ctrl,
        logo: mods.meta,
        ..Mods::default()
    };
    let types = matches!(key, Key::Char(_) | Key::Space);
    if types && !held.alt && !held.ctrl && !held.logo {
        return None;
    }
    Some(KeyEvent {
        action: if pressed {
            Action::Press
        } else {
            Action::Release
        },
        ..KeyEvent::press(key, held)
    })
}

fn vanta_key(key: KeyCode) -> Option<Key> {
    let letter = |c: char| Some(Key::Char(c));
    match key {
        KeyCode::A => letter('a'),
        KeyCode::B => letter('b'),
        KeyCode::C => letter('c'),
        KeyCode::D => letter('d'),
        KeyCode::E => letter('e'),
        KeyCode::F => letter('f'),
        KeyCode::G => letter('g'),
        KeyCode::H => letter('h'),
        KeyCode::I => letter('i'),
        KeyCode::J => letter('j'),
        KeyCode::K => letter('k'),
        KeyCode::L => letter('l'),
        KeyCode::M => letter('m'),
        KeyCode::N => letter('n'),
        KeyCode::O => letter('o'),
        KeyCode::P => letter('p'),
        KeyCode::Q => letter('q'),
        KeyCode::R => letter('r'),
        KeyCode::S => letter('s'),
        KeyCode::T => letter('t'),
        KeyCode::U => letter('u'),
        KeyCode::V => letter('v'),
        KeyCode::W => letter('w'),
        KeyCode::X => letter('x'),
        KeyCode::Y => letter('y'),
        KeyCode::Z => letter('z'),
        KeyCode::Key0 => letter('0'),
        KeyCode::Key1 => letter('1'),
        KeyCode::Key2 => letter('2'),
        KeyCode::Key3 => letter('3'),
        KeyCode::Key4 => letter('4'),
        KeyCode::Key5 => letter('5'),
        KeyCode::Key6 => letter('6'),
        KeyCode::Key7 => letter('7'),
        KeyCode::Key8 => letter('8'),
        KeyCode::Key9 => letter('9'),
        KeyCode::Minus => letter('-'),
        KeyCode::Equals => letter('='),
        KeyCode::LeftBracket => letter('['),
        KeyCode::RightBracket => letter(']'),
        KeyCode::Backslash => letter('\\'),
        KeyCode::Semicolon => letter(';'),
        KeyCode::Apostrophe => letter('\''),
        KeyCode::Grave => letter('`'),
        KeyCode::Comma => letter(','),
        KeyCode::Period => letter('.'),
        KeyCode::Slash => letter('/'),
        KeyCode::Space => Some(Key::Space),
        KeyCode::Enter => Some(Key::Enter),
        KeyCode::Escape => Some(Key::Escape),
        KeyCode::Tab => Some(Key::Tab),
        KeyCode::Backspace => Some(Key::Backspace),
        KeyCode::Delete => Some(Key::Delete),
        KeyCode::Insert => Some(Key::Insert),
        KeyCode::Home => Some(Key::Home),
        KeyCode::End => Some(Key::End),
        KeyCode::PageUp => Some(Key::PageUp),
        KeyCode::PageDown => Some(Key::PageDown),
        KeyCode::Up => Some(Key::Up),
        KeyCode::Down => Some(Key::Down),
        KeyCode::Left => Some(Key::Left),
        KeyCode::Right => Some(Key::Right),
        KeyCode::F1 => Some(Key::F(1)),
        KeyCode::F2 => Some(Key::F(2)),
        KeyCode::F3 => Some(Key::F(3)),
        KeyCode::F4 => Some(Key::F(4)),
        KeyCode::F5 => Some(Key::F(5)),
        KeyCode::F6 => Some(Key::F(6)),
        KeyCode::F7 => Some(Key::F(7)),
        KeyCode::F8 => Some(Key::F(8)),
        KeyCode::F9 => Some(Key::F(9)),
        KeyCode::F10 => Some(Key::F(10)),
        KeyCode::F11 => Some(Key::F(11)),
        KeyCode::F12 => Some(Key::F(12)),
        // aurea doesn't say which side; kitty reports left
        KeyCode::Shift => Some(Key::Modifier(ModifierKey::LeftShift)),
        KeyCode::Control => Some(Key::Modifier(ModifierKey::LeftCtrl)),
        KeyCode::Alt => Some(Key::Modifier(ModifierKey::LeftAlt)),
        KeyCode::Meta => Some(Key::Modifier(ModifierKey::LeftSuper)),
        _ => None,
    }
}

/// Composes conjoining hangul jamo that an input method hands over one at
/// a time into syllables. Other text passes through as it is.
#[derive(Default)]
pub struct TextInputNormalizer {
    pending_jamo: String,
}

impl TextInputNormalizer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn normalize(&mut self, text: &str) -> String {
        let pending = &mut self.pending_jamo;
        if text.is_empty() {
            return String::new();
        }
        if text.chars().all(is_hangul_jamo) {
            pending.push_str(text);
            let composed = compose_hangul_jamo(pending);
            if composed != pending.as_str() {
                let out = composed.into_owned();
                pending.clear();
                return out;
            }
            return String::new();
        }
        let mut out = String::new();
        if !pending.is_empty() {
            out.push_str(&compose_hangul_jamo(pending));
            pending.clear();
        }
        out.push_str(&compose_hangul_jamo(text));
        out
    }

    /// Jamo still waiting for the rest of their syllable, as they are.
    pub fn flush(&mut self) -> String {
        let out = compose_hangul_jamo(&self.pending_jamo).into_owned();
        self.pending_jamo.clear();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{TextInputNormalizer, key_event};
    use aurea::{KeyCode, Modifiers};
    use vanta::keys::{DISAMBIGUATE, EVENT_TYPES, KeyModes, encode};

    fn bytes(key: KeyCode, mods: Modifiers, modes: KeyModes) -> Option<String> {
        let event = key_event(key, mods, true)?;
        Some(String::from_utf8(encode(&event, modes)).expect("ascii"))
    }

    fn key(key: KeyCode, shift: bool, ctrl: bool, alt: bool, app: bool) -> String {
        let mods = Modifiers {
            shift,
            ctrl,
            alt,
            ..Modifiers::default()
        };
        let modes = KeyModes {
            app_cursor: app,
            ..KeyModes::default()
        };
        bytes(key, mods, modes).unwrap_or_default()
    }

    fn terminal_key_bytes(key: KeyCode, mods: Modifiers, app: bool) -> Option<String> {
        let modes = KeyModes {
            app_cursor: app,
            ..KeyModes::default()
        };
        bytes(key, mods, modes).filter(|b| !b.is_empty())
    }

    #[test]
    fn kitty_apps_get_escape_and_ctrl_keys_apart() {
        let kitty = KeyModes {
            kitty: DISAMBIGUATE,
            ..KeyModes::default()
        };
        let none = Modifiers::default();
        let ctrl = Modifiers { ctrl: true, ..none };
        assert_eq!(
            bytes(KeyCode::Escape, none, kitty).as_deref(),
            Some("\x1b[27u")
        );
        assert_eq!(
            bytes(KeyCode::I, ctrl, kitty).as_deref(),
            Some("\x1b[105;5u")
        );
        // a plain enter still types `reset` after an app died mid mode
        assert_eq!(bytes(KeyCode::Enter, none, kitty).as_deref(), Some("\r"));
        // letters stay text, the ime's included
        assert!(key_event(KeyCode::A, none, true).is_none());
    }

    #[test]
    fn releases_go_only_to_apps_that_asked() {
        let none = Modifiers::default();
        let up = key_event(KeyCode::Escape, none, false).expect("event");
        assert!(encode(&up, KeyModes::default()).is_empty());
        let types = KeyModes {
            kitty: DISAMBIGUATE | EVENT_TYPES,
            ..KeyModes::default()
        };
        assert_eq!(encode(&up, types), b"\x1b[27;1:3u");
    }

    #[test]
    fn arrows_follow_application_cursor_mode() {
        assert_eq!(key(KeyCode::Up, false, false, false, false), "\x1b[A");
        assert_eq!(key(KeyCode::Up, false, false, false, true), "\x1bOA");
        assert_eq!(key(KeyCode::Home, false, false, false, true), "\x1bOH");
        assert_eq!(key(KeyCode::Left, false, true, false, true), "\x1b[1;5D");
        assert_eq!(key(KeyCode::Right, true, true, false, false), "\x1b[1;6C");
    }

    #[test]
    fn modified_editing_and_function_keys() {
        assert_eq!(
            key(KeyCode::Backspace, false, false, true, false),
            "\x1b\x7f"
        );
        assert_eq!(key(KeyCode::Backspace, false, true, false, false), "\x08");
        assert_eq!(key(KeyCode::Delete, false, true, false, false), "\x1b[3;5~");
        assert_eq!(key(KeyCode::PageUp, true, false, false, false), "\x1b[5;2~");
        assert_eq!(key(KeyCode::F1, false, false, false, false), "\x1bOP");
        assert_eq!(key(KeyCode::F5, true, false, false, false), "\x1b[15;2~");
        assert_eq!(key(KeyCode::Enter, false, false, true, false), "\x1b\r");
        assert_eq!(key(KeyCode::Tab, true, false, false, false), "\x1b[Z");
    }

    #[test]
    fn ctrl_and_alt_letters() {
        assert_eq!(key(KeyCode::C, false, true, false, false), "\x03");
        assert_eq!(key(KeyCode::B, false, false, true, false), "\x1bb");
        assert_eq!(key(KeyCode::B, true, false, true, false), "\x1bB");
        assert_eq!(key(KeyCode::Tab, true, false, true, false), "\x1b[1;4Z");
        assert_eq!(key(KeyCode::Tab, true, true, false, false), "\x1b[1;6Z");
        assert_eq!(key(KeyCode::X, false, true, true, false), "\x1b\x18");
        assert_eq!(key(KeyCode::Space, false, true, false, false), "\0");
        assert_eq!(
            key(KeyCode::A, false, false, false, false),
            "",
            "letters come as text"
        );
    }

    #[test]
    fn latin_text_is_not_held_back() {
        let mut normalizer = TextInputNormalizer::new();
        assert_eq!(normalizer.normalize("é"), "é");
        assert_eq!(normalizer.normalize("°"), "°");
        assert_eq!(normalizer.flush(), "");
    }

    #[test]
    fn leaves_valid_text_input_unchanged() {
        let mut normalizer = TextInputNormalizer::new();
        assert_eq!(normalizer.normalize("abc"), "abc");
        assert_eq!(normalizer.normalize("\u{AC00}\u{B098}"), "\u{AC00}\u{B098}");
    }

    #[test]
    fn composes_hangul_jamo_text_input() {
        let mut normalizer = TextInputNormalizer::new();
        assert_eq!(
            normalizer.normalize("\u{1100}\u{1161}\u{1102}\u{1161}"),
            "\u{AC00}\u{B098}"
        );
    }

    #[test]
    fn buffers_split_hangul_jamo_text_input() {
        let mut normalizer = TextInputNormalizer::new();
        assert_eq!(normalizer.normalize("\u{1100}"), "");
        assert_eq!(normalizer.normalize("\u{1161}"), "\u{AC00}");
        assert_eq!(normalizer.normalize("\u{1102}"), "");
        assert_eq!(normalizer.normalize("\u{1161}"), "\u{B098}");
    }

    #[test]
    fn flushes_pending_hangul_jamo_text_input() {
        let mut normalizer = TextInputNormalizer::new();
        assert_eq!(normalizer.normalize("\u{1100}"), "");
        assert_eq!(normalizer.flush(), "\u{1100}");
    }

    #[test]
    fn ctrl_punctuation_sends_control_codes() {
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::default()
        };
        let key = |k| terminal_key_bytes(k, ctrl, false);
        assert_eq!(key(KeyCode::LeftBracket).as_deref(), Some("\x1b"));
        assert_eq!(key(KeyCode::Backslash).as_deref(), Some("\x1c"));
        assert_eq!(key(KeyCode::RightBracket).as_deref(), Some("\x1d"));
        assert_eq!(key(KeyCode::Slash).as_deref(), Some("\x1f"));
        assert_eq!(key(KeyCode::Minus), None, "zoom");
        let alt = Modifiers { alt: true, ..ctrl };
        assert_eq!(
            terminal_key_bytes(KeyCode::RightBracket, alt, false).as_deref(),
            Some("\x1b\x1d")
        );
    }
}
