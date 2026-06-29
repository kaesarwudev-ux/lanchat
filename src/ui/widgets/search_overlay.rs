use crate::core::state::AppStateData;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData) {
    let query = state.input.text();

    let popup_area = centered_rect(70, 60, area);

    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(Span::styled(
            " 🔍 Search Messages ",
            Style::default()
                .fg(Color::Rgb(203, 166, 247))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(74, 170, 255)));

    let inner = block.inner(popup_area);
    f.render_widget(block, popup_area);

    // Search input
    let search_area = Rect {
        x: inner.x,
        y: inner.y,
        width: inner.width,
        height: 1,
    };

    let search_line = Line::from(vec![
        Span::styled(" 🔍 ", Style::default().fg(Color::Rgb(137, 180, 250))),
        Span::styled(
            if query.is_empty() {
                "Type to search...".to_string()
            } else {
                query.clone()
            },
            Style::default().fg(Color::Rgb(205, 214, 244)),
        ),
    ]);
    f.render_widget(Paragraph::new(search_line), search_area);

    // Search results
    let results_area = Rect {
        x: inner.x,
        y: inner.y + 2,
        width: inner.width,
        height: inner.height.saturating_sub(2),
    };

    if query.is_empty() {
        let hint = Paragraph::new(Line::from(Span::styled(
            "  Search across all messages, rooms, and users...",
            Style::default().fg(Color::Rgb(108, 112, 134)),
        )));
        f.render_widget(hint, results_area);
    } else {
        // Show search results from state
        let items: Vec<ListItem> = state
            .message_cache
            .iter()
            .flat_map(|(channel_id, messages)| {
                messages.iter().filter_map(|msg| {
                    if msg.content.to_lowercase().contains(&query.to_lowercase()) {
                        Some(ListItem::new(Line::from(vec![
                            Span::styled(
                                format!(" #{} ", &channel_id[..8.min(channel_id.len())]),
                                Style::default().fg(Color::Rgb(137, 180, 250)),
                            ),
                            Span::styled(
                                msg.content[..50.min(msg.content.len())].to_string(),
                                Style::default().fg(Color::Rgb(205, 214, 244)),
                            ),
                        ])))
                    } else {
                        None
                    }
                })
            })
            .take(20)
            .collect();

        if items.is_empty() {
            let no_results = Paragraph::new(Line::from(Span::styled(
                "  No results found",
                Style::default().fg(Color::Rgb(108, 112, 134)),
            )));
            f.render_widget(no_results, results_area);
        } else {
            let list = List::new(items);
            let mut list_state = ListState::default();
            list_state.select(Some(0));
            f.render_stateful_widget(list, results_area, &mut list_state);
        }
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
