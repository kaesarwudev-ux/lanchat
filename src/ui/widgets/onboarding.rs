use crate::core::state::COLOR_PRESETS;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

const LOGO: &str = r#"██╗      ██████╗   ██████╗
██║      ██╔══██╗ ██╔════╝
██║      ██████╔╝ ██║
██║      ██╔══██╗ ██║
███████╗ ██████╔╝ ╚██████╗
╚══════╝ ╚═════╝   ╚═════╝"#;

const APP_NAME: &str = "LocalFirst LanBasedChat";

pub fn draw(
    f: &mut Frame,
    area: Rect,
    selected_field: usize,
    editing: bool,
    username: &str,
    display_name: &str,
    color: &str,
    color_preset_index: usize,
    input_buffer: &str,
    tick: u64,
) {
    let area = centered_rect(75, 80, area);
    f.render_widget(Clear, area);

    let block = Block::default()
        .title(Span::styled(
            format!(" {} — Setup ", APP_NAME),
            Style::default()
                .fg(Color::Rgb(203, 166, 247))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(74, 170, 255)));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();

    // Logo
    for logo_line in LOGO.lines() {
        lines.push(Line::from(Span::styled(
            logo_line.to_string(),
            Style::default()
                .fg(Color::Rgb(74, 170, 255))
                .add_modifier(Modifier::BOLD),
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        APP_NAME,
        Style::default()
            .fg(Color::Rgb(203, 166, 247))
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(Span::styled(
        "Decentralized LAN-First Chat",
        Style::default().fg(Color::Rgb(137, 180, 250)),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━",
        Style::default().fg(Color::Rgb(69, 71, 90)),
    )));
    lines.push(Line::from(""));

    // Helper closures
    let marker = |idx: usize| if idx == selected_field { "▸" } else { " " };
    let label_style = |idx: usize| -> Style {
        if idx == selected_field {
            Style::default()
                .fg(Color::Rgb(203, 166, 247))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(166, 174, 200))
        }
    };
    let value_style = |idx: usize| -> Style {
        if idx == selected_field {
            Style::default().fg(Color::Rgb(205, 214, 244))
        } else {
            Style::default().fg(Color::Rgb(137, 180, 250))
        }
    };

    // Field 0: Username
    let username_display = if selected_field == 0 && editing {
        let cursor = if (tick / 15) % 2 == 0 { "│" } else { " " };
        format!("{}{}", input_buffer, cursor)
    } else {
        username.to_string()
    };

    lines.push(Line::from(vec![
        Span::styled(format!("  {} ", marker(0)), label_style(0)),
        Span::styled("Username:       ", label_style(0)),
        Span::styled(username_display, value_style(0)),
    ]));
    lines.push(Line::from(Span::styled(
        "                alphanumeric + underscores only",
        Style::default().fg(Color::Rgb(88, 91, 112)),
    )));
    lines.push(Line::from(""));

    // Field 1: Display Name
    let display_display = if selected_field == 1 && editing {
        let cursor = if (tick / 15) % 2 == 0 { "│" } else { " " };
        format!("{}{}", input_buffer, cursor)
    } else {
        display_name.to_string()
    };

    lines.push(Line::from(vec![
        Span::styled(format!("  {} ", marker(1)), label_style(1)),
        Span::styled("Display Name:  ", label_style(1)),
        Span::styled(display_display, value_style(1)),
    ]));
    lines.push(Line::from(Span::styled(
        "                shown in chat, can have spaces",
        Style::default().fg(Color::Rgb(88, 91, 112)),
    )));
    lines.push(Line::from(""));

    // Field 2: Color
    lines.push(Line::from(vec![
        Span::styled(format!("  {} ", marker(2)), label_style(2)),
        Span::styled("Profile Color: ", label_style(2)),
    ]));
    lines.push(Line::from(""));

    // Color presets row
    let preset_start = color_preset_index.saturating_sub(4);
    let preset_end = (preset_start + 8).min(COLOR_PRESETS.len());
    let visible_presets = &COLOR_PRESETS[preset_start..preset_end];

    let mut preset_spans = vec![Span::raw("                ")];
    for (i, (hex, name)) in visible_presets.iter().enumerate() {
        let actual_idx = preset_start + i;
        let is_selected = actual_idx == color_preset_index && selected_field == 2;
        let preview_color = parse_hex_color(hex);

        if is_selected {
            preset_spans.push(Span::styled(
                format!(" [{}]", name),
                Style::default()
                    .fg(preview_color)
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            preset_spans.push(Span::styled(
                format!("  {} ", name),
                Style::default().fg(preview_color),
            ));
        }
    }
    lines.push(Line::from(preset_spans));

    // Color preview bar
    let current_preview = parse_hex_color(color);
    lines.push(Line::from(vec![
        Span::raw("                "),
        Span::styled(
            format!("████ {} ", color),
            Style::default().fg(current_preview),
        ),
        Span::styled(
            if selected_field == 2 && !editing {
                "← → to pick"
            } else if selected_field == 2 && editing {
                "type hex or Enter to confirm"
            } else {
                ""
            },
            Style::default().fg(Color::Rgb(88, 91, 112)),
        ),
    ]));

    // Custom hex input (only when editing color)
    if selected_field == 2 && editing {
        let cursor = if (tick / 15) % 2 == 0 { "│" } else { " " };
        lines.push(Line::from(vec![
            Span::raw("                "),
            Span::styled("Custom: ", Style::default().fg(Color::Rgb(137, 180, 250))),
            Span::styled(
                format!("{}{}", input_buffer, cursor),
                Style::default().fg(Color::Rgb(205, 214, 244)),
            ),
        ]));
        // Validate hex
        if !input_buffer.is_empty() {
            let hex = input_buffer.trim_start_matches('#');
            let valid = hex.len() == 6
                && hex.chars().all(|c| c.is_ascii_hexdigit());
            if !valid && !input_buffer.is_empty() {
                lines.push(Line::from(Span::styled(
                    "                Invalid hex code. Use format: #FF5500",
                    Style::default().fg(Color::Rgb(243, 139, 168)),
                )));
            }
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━",
        Style::default().fg(Color::Rgb(69, 71, 90)),
    )));
    lines.push(Line::from(""));

    // Confirm button
    let confirm_style = if selected_field == 3 {
        Style::default()
            .fg(Color::Rgb(30, 30, 46))
            .bg(Color::Rgb(166, 227, 161))
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(Color::Rgb(166, 227, 161))
            .add_modifier(Modifier::BOLD)
    };

    lines.push(Line::from(vec![
        Span::styled(format!("  {} ", marker(3)), label_style(3)),
        Span::styled("  [  CONFIRM  ]  ", confirm_style),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  ↑↓: fields  ←→: color presets  Enter: edit/confirm  Esc: cancel",
        Style::default().fg(Color::Rgb(88, 91, 112)),
    )));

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

pub fn parse_hex_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        ) {
            return Color::Rgb(r, g, b);
        }
    }
    Color::Rgb(122, 92, 255)
}
