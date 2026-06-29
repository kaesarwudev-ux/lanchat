use crate::core::state::{AppStateData, Focus};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};

pub fn draw(f: &mut Frame, state: &AppStateData, tick: u64) {
    let size = f.size();

    if let Some(ref ob) = state.onboarding {
        super::widgets::onboarding::draw(
            f, size, ob.selected_field, ob.editing,
            &ob.username, &ob.display_name, &ob.color,
            ob.color_preset_index, &ob.input_buffer, tick,
        );
        return;
    }

    if let Some(ref sb) = state.settings {
        super::widgets::settings::draw(
            f, size, sb.selected_field, sb.editing,
            &sb.username, &sb.display_name, &sb.color,
            sb.color_preset_index, &sb.status, &sb.input_buffer, tick,
        );
        return;
    }

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(size);

    let horizontal_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(60),
            Constraint::Percentage(20),
        ])
        .split(main_chunks[1]);

    super::widgets::status_bar::draw(f, main_chunks[0], state, tick);
    super::widgets::sidebar::draw(f, horizontal_chunks[0], state, state.focus == Focus::Sidebar);
    super::widgets::message_list::draw(f, horizontal_chunks[1], state, state.focus == Focus::Messages);
    super::widgets::user_list::draw(f, horizontal_chunks[2], state, state.focus == Focus::UserList);
    super::widgets::input_bar::draw(f, main_chunks[2], state, state.focus == Focus::Input);

    if state.focus == Focus::CommandPalette {
        super::widgets::command_palette::draw(f, size, state);
    }
    if state.input.show_autocomplete && state.focus == Focus::Input {
        super::widgets::autocomplete::draw(f, main_chunks[2], state);
    }

    super::widgets::notification_toast::draw(f, size, state);
}
