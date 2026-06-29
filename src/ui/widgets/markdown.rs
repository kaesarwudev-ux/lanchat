use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;

pub fn render_spans(content: &str) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let chars: Vec<char> = content.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        // Bold: **text**
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            if let Some(end) = find_after(&chars, i + 2, "*") {
                let text: String = chars[i + 2..end].iter().collect();
                spans.push(Span::styled(
                    text,
                    Style::default().add_modifier(Modifier::BOLD),
                ));
                i = end + 2;
                continue;
            }
        }

        // Italic: *text*
        if chars[i] == '*' && (i + 1 < chars.len() && chars[i + 1] != '*') {
            if let Some(end) = find_after(&chars, i + 1, "*") {
                let text: String = chars[i + 1..end].iter().collect();
                spans.push(Span::styled(
                    text,
                    Style::default().add_modifier(Modifier::ITALIC),
                ));
                i = end + 1;
                continue;
            }
        }

        // Code: `text`
        if chars[i] == '`' {
            if let Some(end) = find_after(&chars, i + 1, "`") {
                let text: String = chars[i + 1..end].iter().collect();
                spans.push(Span::styled(
                    text,
                    Style::default()
                        .fg(Color::Rgb(249, 226, 175))
                        .bg(Color::Rgb(40, 40, 56)),
                ));
                i = end + 1;
                continue;
            }
        }

        // @mention
        if chars[i] == '@' && i + 1 < chars.len() && chars[i + 1].is_alphanumeric() {
            let name_start = i + 1;
            let name_end = chars[name_start..]
                .iter()
                .position(|&c| !c.is_alphanumeric() && c != '_')
                .map(|p| name_start + p)
                .unwrap_or(chars.len());
            let text: String = chars[i..name_end].iter().collect();
            spans.push(Span::styled(
                text,
                Style::default()
                    .fg(Color::Rgb(203, 166, 247))
                    .add_modifier(Modifier::BOLD),
            ));
            i = name_end;
            continue;
        }

        // #channel
        if chars[i] == '#' && i + 1 < chars.len() && chars[i + 1].is_alphanumeric() {
            let name_start = i + 1;
            let name_end = chars[name_start..]
                .iter()
                .position(|&c| !c.is_alphanumeric() && c != '_' && c != '-')
                .map(|p| name_start + p)
                .unwrap_or(chars.len());
            let text: String = chars[i..name_end].iter().collect();
            spans.push(Span::styled(
                text,
                Style::default().fg(Color::Rgb(137, 180, 250)),
            ));
            i = name_end;
            continue;
        }

        // URL
        if i + 7 <= chars.len() {
            let prefix: String = chars[i..i + 7].iter().collect();
            if prefix.starts_with("http://") || prefix.starts_with("https:") {
                let url_end = chars[i..]
                    .iter()
                    .position(|&c| c == ' ' || c == '\n' || c == '\t')
                    .map(|p| i + p)
                    .unwrap_or(chars.len());
                let text: String = chars[i..url_end].iter().collect();
                spans.push(Span::styled(
                    text,
                    Style::default().fg(Color::Rgb(137, 220, 235)),
                ));
                i = url_end;
                continue;
            }
        }

        // Regular character
        let start = i;
        while i < chars.len()
            && chars[i] != '*'
            && chars[i] != '`'
            && chars[i] != '@'
            && chars[i] != '#'
        {
            i += 1;
            if i + 7 <= chars.len() {
                let prefix: String = chars[i..i + 7].iter().collect();
                if prefix.starts_with("http://") || prefix.starts_with("https:") {
                    break;
                }
            }
        }
        let text: String = chars[start..i].iter().collect();
        if !text.is_empty() {
            spans.push(Span::styled(
                text,
                Style::default().fg(Color::Rgb(205, 214, 244)),
            ));
        }
    }

    spans
}

fn find_after(chars: &[char], start: usize, pattern: &str) -> Option<usize> {
    let pat_chars: Vec<char> = pattern.chars().collect();
    let mut i = start;
    while i + pat_chars.len() <= chars.len() {
        if chars[i..i + pat_chars.len()] == pat_chars[..] {
            return Some(i);
        }
        i += 1;
    }
    None
}
