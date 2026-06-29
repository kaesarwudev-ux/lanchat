use crate::core::state::AppStateData;
use crate::users::PresenceState;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData, username: &str) {
    let peer = state.peers.values().find(|p| {
        p.username == username || p.display_name == username
    });

    let (display_name, presence, peer_id_str, app_version, status_color) = if let Some(peer) = peer {
        let color = match peer.presence {
            PresenceState::Online => Color::Rgb(166, 227, 161),
            PresenceState::Idle => Color::Rgb(249, 226, 175),
            PresenceState::Busy => Color::Rgb(243, 139, 168),
            PresenceState::Offline => Color::Rgb(108, 112, 134),
        };
        (
            peer.display_name.clone(),
            format!("{:?}", peer.presence),
            peer.peer_id.to_string(),
            peer.app_version.clone(),
            color,
        )
    } else {
        (
            username.to_string(),
            "Unknown".to_string(),
            "N/A".to_string(),
            "N/A".to_string(),
            Color::Rgb(108, 112, 134),
        )
    };

    let popup_area = centered_rect(50, 40, area);

    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(Span::styled(
            format!(" 👤 {} ", display_name),
            Style::default()
                .fg(Color::Rgb(203, 166, 247))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(74, 170, 255)));

    let inner = block.inner(popup_area);
    f.render_widget(block, popup_area);

    let lines = vec![
        Line::from(vec![
            Span::styled("  Username: ", Style::default().fg(Color::Rgb(137, 180, 250))),
            Span::styled(username, Style::default().fg(Color::Rgb(205, 214, 244))),
        ]),
        Line::from(vec![
            Span::styled("  Status:   ", Style::default().fg(Color::Rgb(137, 180, 250))),
            Span::styled(&presence, Style::default().fg(status_color)),
        ]),
        Line::from(vec![
            Span::styled("  Peer ID:  ", Style::default().fg(Color::Rgb(137, 180, 250))),
            Span::styled(
                &peer_id_str[..16.min(peer_id_str.len())],
                Style::default().fg(Color::Rgb(166, 174, 200)),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Version:  ", Style::default().fg(Color::Rgb(137, 180, 250))),
            Span::styled(&app_version, Style::default().fg(Color::Rgb(166, 174, 200))),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "  Press Esc to close",
            Style::default().fg(Color::Rgb(88, 91, 112)),
        )),
    ];

    let paragraph = Paragraph::new(lines);
    f.render_widget(paragraph, inner);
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
