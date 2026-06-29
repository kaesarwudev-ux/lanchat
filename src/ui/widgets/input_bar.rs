use crate::core::state::AppStateData;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData, is_focused: bool) {
    let border_color = if is_focused {
        Color::Rgb(74, 170, 255)
    } else {
        Color::Rgb(69, 71, 90)
    };

    let input_text = state.input.text();
    let cursor_pos = state.input.cursor;

    // Build the input line with cursor indicator
    let mut spans: Vec<Span> = Vec::new();

    // Prompt
    let prompt_color = if is_focused {
        Color::Rgb(166, 227, 161)
    } else {
        Color::Rgb(88, 91, 112)
    };

    spans.push(Span::styled(
        " ▸ ",
        Style::default().fg(prompt_color),
    ));

    // Input text
    if input_text.is_empty() && is_focused {
        spans.push(Span::styled(
            "Type a message or / for commands...",
            Style::default().fg(Color::Rgb(88, 91, 112)),
        ));
    } else {
        // Render text with cursor position
        let chars: Vec<char> = input_text.chars().collect();

        // Text before cursor
        let before: String = chars[..cursor_pos].iter().collect();
        // Text after cursor
        let after: String = chars[cursor_pos..].iter().collect();

        if is_focused {
            // Show cursor
            spans.push(Span::styled(before, Style::default().fg(Color::Rgb(205, 214, 244))));
            spans.push(Span::styled(
                "│",
                Style::default()
                    .fg(Color::Rgb(74, 170, 255))
                    .add_modifier(Modifier::SLOW_BLINK),
            ));
            spans.push(Span::styled(after, Style::default().fg(Color::Rgb(205, 214, 244))));
        } else {
            spans.push(Span::styled(
                input_text.clone(),
                Style::default().fg(Color::Rgb(205, 214, 244)),
            ));
        }
    }

    // Channel indicator
    let channel_label = match &state.active_view {
        Some(crate::core::state::ActiveView::Room(room_id)) => {
            state.rooms.get(room_id).map(|r| format!("#{}", r.name)).unwrap_or_default()
        }
        Some(crate::core::state::ActiveView::Dm(_)) => "DM".to_string(),
        _ => String::new(),
    };

    if !channel_label.is_empty() {
        spans.push(Span::styled(
            format!("  [{}]", channel_label),
            Style::default().fg(Color::Rgb(88, 91, 112)),
        ));
    }

    let block = Block::default()
        .title(Span::styled(
            " Message ",
            Style::default()
                .fg(Color::Rgb(137, 180, 250))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));

    let paragraph = Paragraph::new(Line::from(spans)).block(block);
    f.render_widget(paragraph, area);
}
