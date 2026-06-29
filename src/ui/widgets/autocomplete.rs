use crate::core::state::AppStateData;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData) {
    if !state.input.show_autocomplete || state.input.autocomplete_items.is_empty() {
        return;
    }

    let items = &state.input.autocomplete_items;
    let selected = state.input.autocomplete_index.unwrap_or(0);
    let max_visible = 10.min(items.len());

    // Scroll window so selected item is visible
    let scroll_offset = if selected >= max_visible {
        selected - max_visible + 1
    } else {
        0
    };

    // Position autocomplete above the input area
    let popup_height = (max_visible + 2) as u16;
    let popup_area = Rect {
        x: area.x + 4,
        y: area.y.saturating_sub(popup_height),
        width: (area.width - 8).min(70),
        height: popup_height,
    };

    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(74, 170, 255)));

    let inner = block.inner(popup_area);
    f.render_widget(block, popup_area);

    let visible_items: Vec<ListItem> = items
        .iter()
        .skip(scroll_offset)
        .take(max_visible)
        .enumerate()
        .map(|(i, item)| {
            let actual_idx = scroll_offset + i;
            let style = if actual_idx == selected {
                Style::default()
                    .bg(Color::Rgb(40, 40, 60))
                    .fg(Color::Rgb(203, 166, 247))
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Rgb(205, 214, 244))
            };

            ListItem::new(Line::from(Span::styled(format!(" {} ", item), style)))
        })
        .collect();

    let list = List::new(visible_items);
    let mut list_state = ListState::default();
    list_state.select(Some(selected - scroll_offset));
    f.render_stateful_widget(list, inner, &mut list_state);
}
