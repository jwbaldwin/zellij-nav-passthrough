use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Default)]
struct NavPassthrough {
    focused_command: Option<String>,
}

impl NavPassthrough {
    fn is_vim(&self) -> bool {
        self.focused_command
            .as_ref()
            .and_then(|cmd| cmd.split_whitespace().next())
            .and_then(|cmd| cmd.split('/').last())
            .map(|cmd| matches!(cmd, "vim" | "nvim"))
            .unwrap_or(false)
    }

    fn handle_nav(&self, action: NavAction, direction: Direction) {
        if self.is_vim() {
            write(vec![ctrl_char_for_direction(direction)]);
            return;
        }

        match action {
            NavAction::MoveFocus => move_focus(direction),
            NavAction::MoveFocusOrTab => move_focus_or_tab(direction),
        }
    }
}

#[derive(Clone, Copy)]
enum NavAction {
    MoveFocus,
    MoveFocusOrTab,
}

register_plugin!(NavPassthrough);

impl ZellijPlugin for NavPassthrough {
    fn load(&mut self, _: BTreeMap<String, String>) {
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
            PermissionType::WriteToStdin,
        ]);
        subscribe(&[EventType::PaneUpdate, EventType::PermissionRequestResult]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(status) => {
                if status == PermissionStatus::Granted {
                    hide_self();
                }
            }
            Event::PaneUpdate(manifest) => {
                for (_tab, panes) in manifest.panes {
                    for pane in panes {
                        if pane.is_focused && !pane.is_plugin {
                            self.focused_command = pane.terminal_command;
                            return false;
                        }
                    }
                }
                self.focused_command = None;
            }
            _ => {}
        }
        false
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        let Some(direction) = parse_direction(pipe_message.payload.as_deref()) else {
            return false;
        };

        let action = match pipe_message.name.as_str() {
            "move_focus" => NavAction::MoveFocus,
            "move_focus_or_tab" => NavAction::MoveFocusOrTab,
            _ => return false,
        };

        self.handle_nav(action, direction);
        false
    }

    fn render(&mut self, _: usize, _: usize) {}
}

fn parse_direction(direction: Option<&str>) -> Option<Direction> {
    match direction? {
        "left" => Some(Direction::Left),
        "down" => Some(Direction::Down),
        "up" => Some(Direction::Up),
        "right" => Some(Direction::Right),
        _ => None,
    }
}

fn ctrl_char_for_direction(direction: Direction) -> u8 {
    let c = match direction {
        Direction::Left => 'h',
        Direction::Down => 'j',
        Direction::Up => 'k',
        Direction::Right => 'l',
    };
    (c as u8) & 0x1f
}
