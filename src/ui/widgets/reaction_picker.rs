use crate::core::state::AppStateData;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState},
    Frame,
};

const REACTIONS: &[(&str, &str)] = &[
    ("👍", "+1"),
    ("👎", "-1"),
    ("❤️", "heart"),
    ("😂", "laugh"),
    ("🔥", "fire"),
    ("⭐", "star"),
    ("👏", "clap"),
    ("👀", "eyes"),
    ("🚀", "rocket"),
    ("✅", "check"),
    ("❌", "x"),
    ("🎉", "party"),
    ("💯", "100"),
    ("🤔", "think"),
    ("👋", "wave"),
];

pub fn draw(f: &mut Frame, area: Rect, _state: &AppStateData) {
    let popup_area = centered_rect(40, 50, area);

    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(Span::styled(
            " Add Reaction ",
            Style::default()
                .fg(Color::Rgb(203, 166, 247))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(74, 170, 255)));

    let inner = block.inner(popup_area);
    f.render_widget(block, popup_area);

    let items: Vec<ListItem> = REACTIONS
        .iter()
        .map(|(emoji, name)| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {} ", emoji),
                    Style::default().fg(Color::Rgb(205, 214, 244)),
                ),
                Span::styled(
                    format!("  {}", name),
                    Style::default().fg(Color::Rgb(166, 174, 200)),
                ),
            ]))
        })
        .collect();

    let list = List::new(items);
    let mut list_state = ListState::default();
    list_state.select(Some(0));
    f.render_stateful_widget(list, inner, &mut list_state);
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
