use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Default)]
struct NavPassthrough {
    focused_command: Option<String>,
    got_permissions: bool,
}

impl NavPassthrough {
    fn is_vim(&self) -> bool {
        self.focused_command
            .as_ref()
            .map(|cmd| cmd.contains("vim"))
            .unwrap_or(false)
    }
}

register_plugin!(NavPassthrough);

impl ZellijPlugin for NavPassthrough {
    fn load(&mut self, _: BTreeMap<String, String>) {
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
            PermissionType::WriteToStdin,
            PermissionType::InterceptInput,
        ]);
        subscribe(&[
            EventType::PaneUpdate,
            EventType::InterceptedKeyPress,
            EventType::PermissionRequestResult,
        ]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(status) => {
                if status == PermissionStatus::Granted {
                    self.got_permissions = true;
                    intercept_key_presses();
                    hide_self();
                }
            }
            Event::PaneUpdate(manifest) => {
                for (_tab, panes) in manifest.panes {
                    for pane in panes {
                        if pane.is_focused {
                            self.focused_command = pane.terminal_command;
                            return false;
                        }
                    }
                }
                self.focused_command = None;
            }
            Event::InterceptedKeyPress(key) => {
                let dir = match key.bare_key {
                    BareKey::Char('h') if key.has_modifiers(&[KeyModifier::Ctrl]) => Some(Direction::Left),
                    BareKey::Char('j') if key.has_modifiers(&[KeyModifier::Ctrl]) => Some(Direction::Down),
                    BareKey::Char('k') if key.has_modifiers(&[KeyModifier::Ctrl]) => Some(Direction::Up),
                    BareKey::Char('l') if key.has_modifiers(&[KeyModifier::Ctrl]) => Some(Direction::Right),
                    _ => None,
                };

                match dir {
                    Some(d) if !self.is_vim() => move_focus_or_tab(d),
                    _ => forward_key(&key),
                }
            }
            _ => {}
        }
        false
    }

    fn pipe(&mut self, _: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, _: usize, _: usize) {}
}

fn forward_key(key: &KeyWithModifier) {
    let bytes: Vec<u8> = match &key.bare_key {
        BareKey::Char(c) if key.has_modifiers(&[KeyModifier::Ctrl]) => {
            vec![(*c as u8) & 0x1f]
        }
        BareKey::Char(c) => {
            let mut buf = [0u8; 4];
            c.encode_utf8(&mut buf).as_bytes().to_vec()
        }
        BareKey::Enter => vec![13],
        BareKey::Esc => vec![27],
        BareKey::Backspace => vec![127],
        BareKey::Tab => vec![9],
        BareKey::Up => vec![27, 91, 65],
        BareKey::Down => vec![27, 91, 66],
        BareKey::Right => vec![27, 91, 67],
        BareKey::Left => vec![27, 91, 68],
        BareKey::Home => vec![27, 91, 72],
        BareKey::End => vec![27, 91, 70],
        BareKey::PageUp => vec![27, 91, 53, 126],
        BareKey::PageDown => vec![27, 91, 54, 126],
        BareKey::Insert => vec![27, 91, 50, 126],
        BareKey::Delete => vec![27, 91, 51, 126],
        BareKey::F(n) => match n {
            1 => vec![27, 79, 80],
            2 => vec![27, 79, 81],
            3 => vec![27, 79, 82],
            4 => vec![27, 79, 83],
            5 => vec![27, 91, 49, 53, 126],
            6 => vec![27, 91, 49, 55, 126],
            7 => vec![27, 91, 49, 56, 126],
            8 => vec![27, 91, 49, 57, 126],
            9 => vec![27, 91, 50, 48, 126],
            10 => vec![27, 91, 50, 49, 126],
            11 => vec![27, 91, 50, 51, 126],
            12 => vec![27, 91, 50, 52, 126],
            _ => return,
        },
        _ => return,
    };
    write(bytes);
}
