use crate::core::state::AppStateData;
use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData) {
    let matcher = SkimMatcherV2::default();
    let query = state.input.text();
    let query_lower = query.to_lowercase();

    let commands = vec![
        ("/help", "Show available commands"),
        ("/settings", "Open profile settings"),
        ("/join <code>", "Join a room by invite code"),
        ("/create <name>", "Create a new room"),
        ("/invite <user>", "Invite a user to current room"),
        ("/dm <user>", "Open direct messages with a user"),
        ("/nick <name>", "Change your display name"),
        ("/color <hex>", "Set your profile color"),
        ("/theme <name>", "Switch color theme"),
        ("/status <text>", "Set your status message"),
        ("/users", "List users in current channel"),
        ("/search <query>", "Search messages"),
        ("/leave", "Leave current room"),
        ("/rooms", "List all rooms"),
        ("/clear", "Clear the screen"),
        ("/compact", "Toggle compact mode"),
        ("/about", "Show app info"),
    ];

    let mut matches: Vec<(i64, &str, &str)> = commands
        .iter()
        .filter_map(|(cmd, desc)| {
            matcher.fuzzy_match(cmd, &query_lower).map(|score| {
                (score, *cmd, *desc)
            })
        })
        .collect();

    matches.sort_by(|a, b| b.0.cmp(&a.0));

    // Center the palette
    let popup_area = centered_rect(60, 50, area);

    // Clear the area first
    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(Span::styled(
            " ⌘ Command Palette ",
            Style::default()
                .fg(Color::Rgb(203, 166, 247))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(74, 170, 255)));

    let inner = block.inner(popup_area);
    f.render_widget(block, popup_area);

    // Search input at top
    let search_line = Line::from(vec![
        Span::styled(
            " 🔍 ",
            Style::default().fg(Color::Rgb(137, 180, 250)),
        ),
        Span::styled(
            if query.is_empty() { "Search commands..." } else { &query },
            Style::default().fg(Color::Rgb(205, 214, 244)),
        ),
    ]);

    let search_area = Rect {
        x: inner.x,
        y: inner.y,
        width: inner.width,
        height: 1,
    };
    f.render_widget(Paragraph::new(search_line), search_area);

    // Command list
    let list_area = Rect {
        x: inner.x,
        y: inner.y + 2,
        width: inner.width,
        height: inner.height.saturating_sub(2),
    };

    let items: Vec<ListItem> = matches
        .iter()
        .map(|(_, cmd, desc)| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {} ", cmd),
                    Style::default()
                        .fg(Color::Rgb(166, 227, 161))
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("  {}", desc),
                    Style::default().fg(Color::Rgb(166, 174, 200)),
                ),
            ]))
        })
        .collect();

    let list = List::new(items);
    let mut list_state = ListState::default();
    list_state.select(Some(0));
    f.render_stateful_widget(list, list_area, &mut list_state);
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
