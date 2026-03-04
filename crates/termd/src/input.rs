use std::collections::HashMap;

use crate::app::{Action, AppMode};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

/// A key combination: key code + modifier flags.
/// Used as the HashMap key for keybinding lookups.
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub struct KeyCombo {
    pub code: KeyCode,
    pub ctrl: bool,
    pub shift: bool,
}

impl KeyCombo {
    pub fn new(code: KeyCode, ctrl: bool, shift: bool) -> Self {
        Self { code, ctrl, shift }
    }

    pub fn from_event(key: &KeyEvent) -> Self {
        Self {
            code: key.code,
            ctrl: key.modifiers.contains(KeyModifiers::CONTROL),
            shift: key.modifiers.contains(KeyModifiers::SHIFT),
        }
    }
}

/// Keybinding map for all modes. Each mode has its own HashMap<KeyCombo, Action>.
/// Lookups that miss the map fall through to mode-specific default behavior
/// (char insertion in editing, filter char in picker filtering, None otherwise).
pub struct KeyMap {
    pub editing: HashMap<KeyCombo, Action>,
    pub picker: HashMap<KeyCombo, Action>,
    pub picker_filtering: HashMap<KeyCombo, Action>,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            editing: default_editing_bindings(),
            picker: default_picker_bindings(),
            picker_filtering: default_picker_filtering_bindings(),
        }
    }
}

fn default_editing_bindings() -> HashMap<KeyCombo, Action> {
    let mut m = HashMap::new();

    // Ctrl shortcuts
    m.insert(KeyCombo::new(KeyCode::Char('s'), true, false), Action::Save);
    m.insert(KeyCombo::new(KeyCode::Char('q'), true, false), Action::Quit);
    m.insert(KeyCombo::new(KeyCode::Char('w'), true, false), Action::Quit);
    m.insert(
        KeyCombo::new(KeyCode::Char('o'), true, false),
        Action::SwitchToFilePicker,
    );
    m.insert(
        KeyCombo::new(KeyCode::Char('a'), true, false),
        Action::SelectAll,
    );
    m.insert(KeyCombo::new(KeyCode::Char('z'), true, false), Action::Undo);
    m.insert(KeyCombo::new(KeyCode::Char('y'), true, false), Action::Redo);
    m.insert(
        KeyCombo::new(KeyCode::Char('d'), true, false),
        Action::DeleteForward,
    );
    m.insert(KeyCombo::new(KeyCode::Char('c'), true, false), Action::Copy);
    m.insert(KeyCombo::new(KeyCode::Char('x'), true, false), Action::Cut);
    m.insert(
        KeyCombo::new(KeyCode::Char('v'), true, false),
        Action::Paste,
    );

    // Navigation
    m.insert(KeyCombo::new(KeyCode::Up, false, false), Action::MoveUp);
    m.insert(KeyCombo::new(KeyCode::Down, false, false), Action::MoveDown);
    m.insert(KeyCombo::new(KeyCode::Left, false, false), Action::MoveLeft);
    m.insert(
        KeyCombo::new(KeyCode::Right, false, false),
        Action::MoveRight,
    );
    // Editing keys
    m.insert(
        KeyCombo::new(KeyCode::Backspace, false, false),
        Action::DeleteBack,
    );
    m.insert(
        KeyCombo::new(KeyCode::Delete, false, false),
        Action::DeleteForward,
    );
    m.insert(KeyCombo::new(KeyCode::Enter, false, false), Action::NewLine);
    m.insert(
        KeyCombo::new(KeyCode::Tab, false, false),
        Action::InsertChar('\t'),
    );
    m
}

fn default_picker_bindings() -> HashMap<KeyCombo, Action> {
    let mut m = HashMap::new();

    m.insert(KeyCombo::new(KeyCode::Char('q'), true, false), Action::Quit);
    m.insert(KeyCombo::new(KeyCode::Char('w'), true, false), Action::Quit);

    m.insert(KeyCombo::new(KeyCode::Up, false, false), Action::PickerUp);
    m.insert(
        KeyCombo::new(KeyCode::Char('k'), false, false),
        Action::PickerUp,
    );
    m.insert(
        KeyCombo::new(KeyCode::Down, false, false),
        Action::PickerDown,
    );
    m.insert(
        KeyCombo::new(KeyCode::Char('j'), false, false),
        Action::PickerDown,
    );
    m.insert(
        KeyCombo::new(KeyCode::Enter, false, false),
        Action::PickerOpen,
    );
    m.insert(
        KeyCombo::new(KeyCode::Backspace, false, false),
        Action::PickerBack,
    );
    m.insert(
        KeyCombo::new(KeyCode::Char('/'), false, false),
        Action::PickerStartFilter,
    );
    m.insert(
        KeyCombo::new(KeyCode::Esc, false, false),
        Action::PickerCancelFilter,
    );

    m
}

fn default_picker_filtering_bindings() -> HashMap<KeyCombo, Action> {
    let mut m = HashMap::new();

    m.insert(
        KeyCombo::new(KeyCode::Esc, false, false),
        Action::PickerCancelFilter,
    );
    m.insert(
        KeyCombo::new(KeyCode::Enter, false, false),
        Action::PickerOpen,
    );
    m.insert(
        KeyCombo::new(KeyCode::Backspace, false, false),
        Action::PickerFilterDelete,
    );
    m.insert(KeyCombo::new(KeyCode::Up, false, false), Action::PickerUp);
    m.insert(
        KeyCombo::new(KeyCode::Down, false, false),
        Action::PickerDown,
    );

    m
}

/// Resolve a key event to an Action using the KeyMap.
pub fn handle_key_event(key: KeyEvent, mode: AppMode, filtering: bool, key_map: &KeyMap) -> Action {
    let combo = KeyCombo::from_event(&key);

    match mode {
        AppMode::FilePicker => {
            let map = if filtering {
                &key_map.picker_filtering
            } else {
                &key_map.picker
            };

            if let Some(action) = map.get(&combo) {
                return action.clone();
            }

            // Fallback: in filtering mode, printable chars become filter input
            if filtering {
                if let KeyCode::Char(c) = key.code {
                    if !combo.ctrl {
                        return Action::PickerFilterChar(c);
                    }
                }
            }

            Action::None
        }
        AppMode::Editing => {
            if let Some(action) = key_map.editing.get(&combo) {
                return action.clone();
            }

            // Fallback: ignore unmapped Ctrl combos, insert printable chars
            if combo.ctrl {
                return Action::None;
            }
            if let KeyCode::Char(c) = key.code {
                return Action::InsertChar(c);
            }

            Action::None
        }
    }
}

pub fn handle_mouse_event(mouse: MouseEvent, dragging: bool, mode: AppMode) -> Action {
    match mode {
        AppMode::FilePicker => match mouse.kind {
            MouseEventKind::ScrollUp => Action::PickerScrollUp,
            MouseEventKind::ScrollDown => Action::PickerScrollDown,
            _ => Action::None,
        },
        AppMode::Editing => match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => Action::MouseClick(mouse.column, mouse.row),
            MouseEventKind::Drag(MouseButton::Left) => {
                if dragging {
                    Action::MouseDrag(mouse.column, mouse.row)
                } else {
                    Action::MouseDragStart(mouse.column, mouse.row)
                }
            }
            MouseEventKind::ScrollUp => Action::ScrollUp,
            MouseEventKind::ScrollDown => Action::ScrollDown,
            _ => Action::None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_key(code: KeyCode, ctrl: bool, shift: bool) -> KeyEvent {
        let mut modifiers = KeyModifiers::NONE;
        if ctrl {
            modifiers |= KeyModifiers::CONTROL;
        }
        if shift {
            modifiers |= KeyModifiers::SHIFT;
        }
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn test_editing_ctrl_s_saves() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Char('s'), true, false),
            AppMode::Editing,
            false,
            &km,
        );
        assert_eq!(action, Action::Save);
    }

    #[test]
    fn test_editing_char_inserts() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Char('a'), false, false),
            AppMode::Editing,
            false,
            &km,
        );
        assert_eq!(action, Action::InsertChar('a'));
    }

    #[test]
    fn test_editing_unknown_ctrl_is_none() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Char('p'), true, false),
            AppMode::Editing,
            false,
            &km,
        );
        assert_eq!(action, Action::None);
    }

    #[test]
    fn test_editing_shift_arrow_is_none() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Up, false, true),
            AppMode::Editing,
            false,
            &km,
        );
        assert_eq!(action, Action::None);
    }

    #[test]
    fn test_picker_j_moves_down() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Char('j'), false, false),
            AppMode::FilePicker,
            false,
            &km,
        );
        assert_eq!(action, Action::PickerDown);
    }

    #[test]
    fn test_picker_filter_char() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Char('r'), false, false),
            AppMode::FilePicker,
            true,
            &km,
        );
        assert_eq!(action, Action::PickerFilterChar('r'));
    }

    #[test]
    fn test_picker_filter_esc_cancels() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Esc, false, false),
            AppMode::FilePicker,
            true,
            &km,
        );
        assert_eq!(action, Action::PickerCancelFilter);
    }

    #[test]
    fn test_picker_slash_starts_filter() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Char('/'), false, false),
            AppMode::FilePicker,
            false,
            &km,
        );
        assert_eq!(action, Action::PickerStartFilter);
    }

    #[test]
    fn test_editing_enter_newline() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Enter, false, false),
            AppMode::Editing,
            false,
            &km,
        );
        assert_eq!(action, Action::NewLine);
    }

    #[test]
    fn test_editing_esc_is_none() {
        let km = KeyMap::default();
        let action = handle_key_event(
            make_key(KeyCode::Esc, false, false),
            AppMode::Editing,
            false,
            &km,
        );
        assert_eq!(action, Action::None);
    }
}
