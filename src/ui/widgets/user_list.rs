use crate::core::state::AppStateData;
use crate::users::PresenceState;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Padding},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData, is_focused: bool) {
    let border_color = if is_focused {
        Color::Rgb(74, 170, 255)
    } else {
        Color::Rgb(69, 71, 90)
    };

    let mut items: Vec<ListItem> = Vec::new();

    // Self
    items.push(ListItem::new(Line::from(vec![
        Span::styled(" ● ", Style::default().fg(Color::Rgb(166, 227, 161))),
        Span::styled(
            format!("{} (You)", state.user.display_name),
            Style::default()
                .fg(Color::Rgb(205, 214, 244))
                .add_modifier(Modifier::BOLD),
        ),
    ])));

    if let Some(ref status) = state.user.status {
        if !status.is_empty() {
            items.push(ListItem::new(Line::from(Span::styled(
                format!("     {}", status),
                Style::default().fg(Color::Rgb(108, 112, 134)),
            ))));
        }
    }

    // Collect peers by presence
    let mut online_peers: Vec<_> = state.peers.iter()
        .filter(|(_, p)| p.presence == PresenceState::Online)
        .collect();
    online_peers.sort_by_key(|(_, p)| &p.display_name);

    let mut idle_peers: Vec<_> = state.peers.iter()
        .filter(|(_, p)| p.presence == PresenceState::Idle)
        .collect();
    idle_peers.sort_by_key(|(_, p)| &p.display_name);

    let mut busy_peers: Vec<_> = state.peers.iter()
        .filter(|(_, p)| p.presence == PresenceState::Busy)
        .collect();
    busy_peers.sort_by_key(|(_, p)| &p.display_name);

    let mut offline_peers: Vec<_> = state.peers.iter()
        .filter(|(_, p)| p.presence == PresenceState::Offline)
        .collect();
    offline_peers.sort_by_key(|(_, p)| &p.display_name);

    // Online section
    if !online_peers.is_empty() {
        items.push(ListItem::new(Line::from(Span::raw(""))));
        items.push(ListItem::new(Line::from(Span::styled(
            format!(" ONLINE — {}", online_peers.len()),
            Style::default()
                .fg(Color::Rgb(166, 227, 161))
                .add_modifier(Modifier::BOLD),
        ))));
        for (_, peer) in &online_peers {
            items.push(ListItem::new(Line::from(vec![
                Span::styled(" ● ", Style::default().fg(Color::Rgb(166, 227, 161))),
                Span::styled(peer.display_name.clone(), Style::default().fg(Color::Rgb(205, 214, 244))),
            ])));
        }
    }

    // Idle section
    if !idle_peers.is_empty() {
        items.push(ListItem::new(Line::from(Span::raw(""))));
        items.push(ListItem::new(Line::from(Span::styled(
            format!(" IDLE — {}", idle_peers.len()),
            Style::default()
                .fg(Color::Rgb(249, 226, 175))
                .add_modifier(Modifier::BOLD),
        ))));
        for (_, peer) in &idle_peers {
            items.push(ListItem::new(Line::from(vec![
                Span::styled(" ● ", Style::default().fg(Color::Rgb(249, 226, 175))),
                Span::styled(peer.display_name.clone(), Style::default().fg(Color::Rgb(186, 194, 222))),
            ])));
        }
    }

    // Busy section
    if !busy_peers.is_empty() {
        items.push(ListItem::new(Line::from(Span::raw(""))));
        items.push(ListItem::new(Line::from(Span::styled(
            format!(" BUSY — {}", busy_peers.len()),
            Style::default()
                .fg(Color::Rgb(243, 139, 168))
                .add_modifier(Modifier::BOLD),
        ))));
        for (_, peer) in &busy_peers {
            items.push(ListItem::new(Line::from(vec![
                Span::styled(" ● ", Style::default().fg(Color::Rgb(243, 139, 168))),
                Span::styled(peer.display_name.clone(), Style::default().fg(Color::Rgb(186, 194, 222))),
            ])));
        }
    }

    // Offline section
    if !offline_peers.is_empty() && state.ui_state.show_offline_users {
        items.push(ListItem::new(Line::from(Span::raw(""))));
        items.push(ListItem::new(Line::from(Span::styled(
            format!(" OFFLINE — {}", offline_peers.len()),
            Style::default()
                .fg(Color::Rgb(108, 112, 134))
                .add_modifier(Modifier::BOLD),
        ))));
        for (_, peer) in &offline_peers {
            items.push(ListItem::new(Line::from(vec![
                Span::styled(" ● ", Style::default().fg(Color::Rgb(108, 112, 134))),
                Span::styled(peer.display_name.clone(), Style::default().fg(Color::Rgb(88, 91, 112))),
            ])));
        }
    }

    let block = Block::default()
        .title(Span::styled(
            " Peers ",
            Style::default()
                .fg(Color::Rgb(137, 180, 250))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .padding(Padding::new(0, 0, 0, 0));

    let list = List::new(items).block(block);
    f.render_widget(list, area);
}
