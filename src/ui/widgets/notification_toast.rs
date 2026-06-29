use crate::core::state::AppStateData;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData) {
    // Show only recent unread notifications as toasts
    let recent_notifications: Vec<_> = state
        .notifications
        .iter()
        .filter(|n| !n.read)
        .rev()
        .take(3)
        .collect();

    if recent_notifications.is_empty() {
        return;
    }

    let toast_count = recent_notifications.len() as u16;
    let toast_area = Rect {
        x: area.x + area.width.saturating_sub(40),
        y: area.y + 1,
        width: 38,
        height: toast_count * 2 + 1,
    };

    f.render_widget(Clear, toast_area);

    for (i, notif) in recent_notifications.iter().enumerate() {
        let toast_rect = Rect {
            x: toast_area.x,
            y: toast_area.y + (i as u16) * 2,
            width: toast_area.width,
            height: 2,
        };

        let toast = Paragraph::new(Line::from(vec![
            Span::styled(
                " 🔔 ",
                Style::default().fg(Color::Rgb(243, 139, 168)),
            ),
            Span::styled(
                notif.message.clone(),
                Style::default().fg(Color::Rgb(205, 214, 244)),
            ),
        ]))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(243, 139, 168)))
                .style(Style::default().bg(Color::Rgb(30, 30, 46))),
        );

        f.render_widget(toast, toast_rect);
    }
}
