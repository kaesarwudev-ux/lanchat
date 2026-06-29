use crate::core::state::AppStateData;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph, Wrap},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData, is_focused: bool) {
    let border_color = if is_focused {
        Color::Rgb(74, 170, 255)
    } else {
        Color::Rgb(69, 71, 90)
    };

    let channel_name = match &state.active_view {
        Some(crate::core::state::ActiveView::Room(room_id)) => {
            state.rooms.get(room_id).map(|r| r.name.clone()).unwrap_or_else(|| "Unknown".to_string())
        }
        Some(crate::core::state::ActiveView::Dm(dm_id)) => {
            let self_id = state.identity.peer_id;
            let dm = state.dms.get(dm_id);
            if let Some(dm) = dm {
                let self_user_id = crate::core::UserId(self_id.0);
                let other_id = if dm.user_a == self_user_id { dm.user_b } else { dm.user_a };
                let other_peer_id = crate::core::PeerId(other_id.0);
                state.peers.get(&other_peer_id)
                    .map(|p| format!("DM: {}", p.display_name))
                    .unwrap_or_else(|| "DM: Unknown".to_string())
            } else {
                "Direct Message".to_string()
            }
        }
        Some(crate::core::state::ActiveView::Settings) => "Settings".to_string(),
        None => "LanChat".to_string(),
    };

    let messages = state.current_messages();

    if messages.is_empty() {
        let empty_text = match &state.active_view {
            Some(crate::core::state::ActiveView::Room(_)) => {
                vec![
                    Line::from(""),
                    Line::from(Span::styled(
                        "No messages yet",
                        Style::default().fg(Color::Rgb(108, 112, 134)),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Start typing to send a message",
                        Style::default().fg(Color::Rgb(88, 91, 112)),
                    )),
                ]
            }
            Some(crate::core::state::ActiveView::Dm(_)) => {
                vec![
                    Line::from(""),
                    Line::from(Span::styled(
                        "No messages yet",
                        Style::default().fg(Color::Rgb(108, 112, 134)),
                    )),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Say hello!",
                        Style::default().fg(Color::Rgb(88, 91, 112)),
                    )),
                ]
            }
            _ => {
                vec![
                    Line::from(""),
                    Line::from(Span::styled(
                        "Select a channel to start chatting",
                        Style::default().fg(Color::Rgb(108, 112, 134)),
                    )),
                ]
            }
        };

        let paragraph = Paragraph::new(empty_text)
            .block(
                Block::default()
                    .title(Span::styled(
                        format!(" # {} ", channel_name),
                        Style::default()
                            .fg(Color::Rgb(203, 166, 247))
                            .add_modifier(Modifier::BOLD),
                    ))
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(border_color))
                    .padding(Padding::new(1, 1, 0, 0)),
            )
            .alignment(ratatui::layout::Alignment::Center);

        f.render_widget(paragraph, area);
        return;
    }

    // Calculate scroll offset to show latest messages
    let visible_height = area.height.saturating_sub(2) as usize; // border
    let total_messages = messages.len();
    let max_offset = total_messages.saturating_sub(visible_height);
    let scroll_offset = state.message_scroll.offset.min(max_offset);

    let start_idx = if total_messages > visible_height + scroll_offset {
        total_messages - visible_height - scroll_offset
    } else {
        0
    };
    let end_idx = std::cmp::min(start_idx + visible_height, total_messages);

    let mut lines: Vec<Line> = Vec::new();

    for msg in &messages[start_idx..end_idx] {
        let author_name = if msg.author_id == state.identity.peer_id {
            state.user.display_name.clone()
        } else {
            state.peers.get(&msg.author_id)
                .map(|p| p.display_name.clone())
                .unwrap_or_else(|| "Unknown".to_string())
        };

        let author_color = if msg.author_id == state.identity.peer_id {
            Color::Rgb(166, 227, 161) // Green for self
        } else {
            // Derive color from user profile or use a hash-based color
            let hash = msg.author_id.0.as_u128() % 6;
            match hash {
                0 => Color::Rgb(203, 166, 247), // Mauve
                1 => Color::Rgb(137, 180, 250), // Sapphire
                2 => Color::Rgb(166, 227, 161), // Green
                3 => Color::Rgb(249, 226, 175), // Yellow
                4 => Color::Rgb(243, 139, 168), // Red
                _ => Color::Rgb(137, 220, 235), // Sky
            }
        };

        let timestamp = chrono::DateTime::from_timestamp(msg.timestamp, 0)
            .map(|dt| dt.format("%H:%M").to_string())
            .unwrap_or_else(|| "??:??".to_string());

        // Format: [HH:MM] AuthorName: message content
        let mut spans = vec![
            Span::styled(
                format!("[{}] ", timestamp),
                Style::default().fg(Color::Rgb(88, 91, 112)),
            ),
            Span::styled(
                format!("{}: ", author_name),
                Style::default()
                    .fg(author_color)
                    .add_modifier(Modifier::BOLD),
            ),
        ];

        // Add edit indicator
        if msg.is_edited {
            spans.push(Span::styled(
                "(edited) ",
                Style::default().fg(Color::Rgb(88, 91, 112)),
            ));
        }

        // Add message content (with basic markdown-lite)
        let content = render_message_content(&msg.content);
        spans.push(Span::styled(content, Style::default().fg(Color::Rgb(205, 214, 244))));

        lines.push(Line::from(spans));
    }

    // Show scroll indicator
    if scroll_offset > 0 {
        lines.insert(
            0,
            Line::from(Span::styled(
                format!("  ↑ {} messages above", scroll_offset),
                Style::default().fg(Color::Rgb(88, 91, 112)),
            )),
        );
    }

    let block = Block::default()
        .title(Span::styled(
            format!(" # {} ", channel_name),
            Style::default()
                .fg(Color::Rgb(203, 166, 247))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .padding(Padding::new(1, 1, 0, 0));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((0, 0));

    f.render_widget(paragraph, area);
}

fn render_message_content(content: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = content.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        // Bold: **text**
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            if let Some(end) = content[i + 2..].find("**") {
                result.push_str(&content[i + 2..i + 2 + end]);
                i += end + 4;
                continue;
            }
        }

        // Italic: *text*
        if chars[i] == '*' && (i + 1 < chars.len() && chars[i + 1] != '*') {
            if let Some(end) = content[i + 1..].find('*') {
                result.push_str(&content[i + 1..i + 1 + end]);
                i += end + 2;
                continue;
            }
        }

        // Code: `text`
        if chars[i] == '`' {
            if let Some(end) = content[i + 1..].find('`') {
                result.push_str(&content[i + 1..i + 1 + end]);
                i += end + 2;
                continue;
            }
        }

        // Quote: > text
        if chars[i] == '>' && (i == 0 || chars[i - 1] == '\n') {
            result.push_str("│ ");
            i += 1;
            continue;
        }

        result.push(chars[i]);
        i += 1;
    }

    result
}
