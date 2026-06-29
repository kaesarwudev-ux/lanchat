use crate::core::state::AppStateData;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData, tick: u64) {
    let peer_count = state.peers.len();
    let online_count = state
        .peers
        .values()
        .filter(|p| p.presence == crate::users::PresenceState::Online)
        .count();

    let unread = state.unread_count();

    let mut spans = vec![
        Span::styled(
            " 🖥️ LocalFirst ",
            Style::default()
                .fg(Color::Rgb(203, 166, 247))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("│", Style::default().fg(Color::Rgb(69, 71, 90))),
        Span::styled(
            format!(" {} online", online_count),
            Style::default().fg(Color::Rgb(166, 227, 161)),
        ),
    ];

    if peer_count > online_count {
        spans.push(Span::styled(
            format!(" ({} total)", peer_count),
            Style::default().fg(Color::Rgb(108, 112, 134)),
        ));
    }

    // Connection status
    spans.push(Span::styled(
        " │ ",
        Style::default().fg(Color::Rgb(69, 71, 90)),
    ));

    if peer_count > 0 {
        spans.push(Span::styled(
            "● Connected",
            Style::default().fg(Color::Rgb(166, 227, 161)),
        ));
    } else {
        // Animated searching dots
        let dot_count = ((tick / 8) % 4) as usize;
        let dots: String = ".".repeat(dot_count);
        spans.push(Span::styled(
            format!("○ Searching{}", dots),
            Style::default().fg(Color::Rgb(249, 226, 175)),
        ));
    }

    // Typing indicators
    let typing_peers: Vec<String> = state
        .typing_indicators
        .iter()
        .filter(|t| {
            let now = chrono::Utc::now().timestamp();
            (now - t.started_at) < 5 // Only show if typing within last 5 seconds
        })
        .filter_map(|t| {
            state.peers.get(&t.peer_id).map(|p| p.display_name.clone())
        })
        .collect();

    if !typing_peers.is_empty() {
        spans.push(Span::styled(
            " │ ",
            Style::default().fg(Color::Rgb(69, 71, 90)),
        ));
        let typing_text = if typing_peers.len() == 1 {
            let dot_count = ((tick / 5) % 4) as usize;
            let dots: String = ".".repeat(dot_count);
            format!("💬 {} is typing{}", typing_peers[0], dots)
        } else {
            format!("💬 {} people typing", typing_peers.len())
        };
        spans.push(Span::styled(
            typing_text,
            Style::default().fg(Color::Rgb(137, 180, 250)),
        ));
    }

    // Unread notifications
    if unread > 0 {
        spans.push(Span::styled(
            " │ ",
            Style::default().fg(Color::Rgb(69, 71, 90)),
        ));
        spans.push(Span::styled(
            format!(" 🔔 {} unread", unread),
            Style::default().fg(Color::Rgb(243, 139, 168)),
        ));
    }

    // Focus indicator
    spans.push(Span::styled(
        " │ ",
        Style::default().fg(Color::Rgb(69, 71, 90)),
    ));

    let focus_label = match state.focus {
        crate::core::state::Focus::Sidebar => "Sidebar",
        crate::core::state::Focus::Messages => "Messages",
        crate::core::state::Focus::Input => "Input",
        crate::core::state::Focus::UserList => "Users",
        crate::core::state::Focus::CommandPalette => "Commands",
    };

    spans.push(Span::styled(
        format!("[{}]", focus_label),
        Style::default().fg(Color::Rgb(137, 180, 250)),
    ));

    // Keyboard hints
    let hints = match state.focus {
        crate::core::state::Focus::Sidebar => "↑↓:select Enter:open ←→:switch",
        crate::core::state::Focus::Messages => "↑↓:scroll ←→:switch j/k:vim",
        crate::core::state::Focus::Input => "Enter:send Esc:back Tab:switch",
        crate::core::state::Focus::UserList => "←→:switch ↑:sidebar",
        crate::core::state::Focus::CommandPalette => "↑↓:navigate Enter:select Esc:close",
    };

    spans.push(Span::styled(
        format!(" {} ", hints),
        Style::default().fg(Color::Rgb(88, 91, 112)),
    ));

    let paragraph = Paragraph::new(Line::from(spans));
    f.render_widget(paragraph, area);
}
