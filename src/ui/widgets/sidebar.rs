use crate::core::state::AppStateData;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Padding},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, state: &AppStateData, is_focused: bool) {
    let border_color = if is_focused {
        Color::Rgb(74, 170, 255)
    } else {
        Color::Rgb(69, 71, 90)
    };

    let mut items: Vec<ListItem> = Vec::new();

    // Header
    let peer_count = state.peers.len();
    items.push(ListItem::new(Line::from(Span::styled(
        format!(" 🖥️ LANCHAT ({}) ", peer_count),
        Style::default()
            .fg(Color::Rgb(203, 166, 247))
            .add_modifier(Modifier::BOLD),
    ))));
    items.push(ListItem::new(Line::from(Span::styled(
        " ────────────────",
        Style::default().fg(Color::Rgb(69, 71, 90)),
    ))));

    // Channels header
    items.push(ListItem::new(Line::from(Span::styled(
        " 📁 CHANNELS",
        Style::default()
            .fg(Color::Rgb(137, 180, 250))
            .add_modifier(Modifier::BOLD),
    ))));

    if state.rooms.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "   No rooms yet",
            Style::default().fg(Color::Rgb(88, 91, 112)),
        ))));
        items.push(ListItem::new(Line::from(Span::styled(
            "   /join <code> or /create",
            Style::default().fg(Color::Rgb(88, 91, 112)),
        ))));
    } else {
        let mut sorted_rooms: Vec<_> = state.rooms.iter().collect();
        sorted_rooms.sort_by(|(a_id, _), (b_id, _)| {
            let a_time = state.last_message_times.get(&a_id.0.to_string()).copied().unwrap_or(0);
            let b_time = state.last_message_times.get(&b_id.0.to_string()).copied().unwrap_or(0);
            b_time.cmp(&a_time)
        });

        for (room_id, room) in sorted_rooms {
            let is_current = matches!(
                &state.active_view,
                Some(crate::core::state::ActiveView::Room(id)) if id == room_id
            );
            let unread = state.room_unread_counts.get(room_id).copied().unwrap_or(0);
            let prefix = if is_current { " › " } else { "   " };
            let name_display = if room.name.len() > 16 {
                format!("{}…", &room.name[..15])
            } else {
                room.name.clone()
            };

            let name_style = if is_current {
                Style::default()
                    .fg(Color::Rgb(203, 166, 247))
                    .add_modifier(Modifier::BOLD)
            } else if unread > 0 {
                Style::default().fg(Color::Rgb(205, 214, 244))
            } else {
                Style::default().fg(Color::Rgb(166, 174, 200))
            };

            let mut line_spans = vec![
                Span::styled(prefix, Style::default().fg(Color::Rgb(88, 91, 112))),
                Span::styled(name_display, name_style),
            ];
            if unread > 0 {
                line_spans.push(Span::styled(
                    format!(" ({})", unread),
                    Style::default().fg(Color::Rgb(243, 139, 168)),
                ));
            }
            items.push(ListItem::new(Line::from(line_spans)));
        }
    }

    // DMs section
    items.push(ListItem::new(Line::from(Span::raw(""))));
    items.push(ListItem::new(Line::from(Span::styled(
        " 💬 DIRECT MESSAGES",
        Style::default()
            .fg(Color::Rgb(137, 180, 250))
            .add_modifier(Modifier::BOLD),
    ))));

    if state.dms.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "   No conversations",
            Style::default().fg(Color::Rgb(88, 91, 112)),
        ))));
        items.push(ListItem::new(Line::from(Span::styled(
            "   /dm <username>",
            Style::default().fg(Color::Rgb(88, 91, 112)),
        ))));
    } else {
        let mut sorted_dms: Vec<_> = state.dms.iter().collect();
        sorted_dms.sort_by(|(a_id, _), (b_id, _)| {
            let a_time = state.last_message_times.get(&a_id.0.to_string()).copied().unwrap_or(0);
            let b_time = state.last_message_times.get(&b_id.0.to_string()).copied().unwrap_or(0);
            b_time.cmp(&a_time)
        });
        for (dm_id, dm) in sorted_dms {
            let is_current = matches!(
                &state.active_view,
                Some(crate::core::state::ActiveView::Dm(id)) if id == dm_id
            );
            let unread = state.dm_unread_counts.get(dm_id).copied().unwrap_or(0);
            let self_id = state.identity.peer_id;
            let self_user_id = crate::core::UserId(self_id.0);
            let other_id = if dm.user_a == self_user_id { dm.user_b } else { dm.user_a };
            let other_peer_id = crate::core::PeerId(other_id.0);
            let other_name = state.peers.get(&other_peer_id)
                .map(|p| p.display_name.clone())
                .unwrap_or_else(|| "Unknown".to_string());
            let prefix = if is_current { " › " } else { "   " };

            let name_style = if is_current {
                Style::default()
                    .fg(Color::Rgb(203, 166, 247))
                    .add_modifier(Modifier::BOLD)
            } else if unread > 0 {
                Style::default().fg(Color::Rgb(205, 214, 244))
            } else {
                Style::default().fg(Color::Rgb(166, 174, 200))
            };

            let mut line_spans = vec![
                Span::styled(prefix, Style::default().fg(Color::Rgb(88, 91, 112))),
                Span::styled(other_name, name_style),
            ];
            if unread > 0 {
                line_spans.push(Span::styled(
                    format!(" ({})", unread),
                    Style::default().fg(Color::Rgb(243, 139, 168)),
                ));
            }
            items.push(ListItem::new(Line::from(line_spans)));
        }
    }

    // Favorites section
    if !state.favorites.is_empty() {
        items.push(ListItem::new(Line::from(Span::raw(""))));
        items.push(ListItem::new(Line::from(Span::styled(
            " ⭐ FAVORITES",
            Style::default()
                .fg(Color::Rgb(249, 226, 175))
                .add_modifier(Modifier::BOLD),
        ))));

        for fav_id in &state.favorites {
            if let Some(room) = state.rooms.get(fav_id) {
                let is_current = matches!(
                    &state.active_view,
                    Some(crate::core::state::ActiveView::Room(id)) if id == fav_id
                );
                let prefix = if is_current { " › " } else { "   " };
                let name_style = if is_current {
                    Style::default()
                        .fg(Color::Rgb(203, 166, 247))
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Rgb(249, 226, 175))
                };

                items.push(ListItem::new(Line::from(vec![
                    Span::styled(prefix, Style::default().fg(Color::Rgb(88, 91, 112))),
                    Span::styled(room.name.clone(), name_style),
                ])));
            }
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .padding(Padding::new(0, 0, 0, 0));

    let list = List::new(items).block(block);
    let mut list_state = ListState::default();
    list_state.select(Some(state.sidebar.selected_index));
    f.render_stateful_widget(list, area, &mut list_state);
}
