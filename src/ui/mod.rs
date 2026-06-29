pub mod components;
pub mod input;
pub mod layout;
pub mod widgets;

use crate::core::events::{EventBus, SystemEvent, UiAction};
use crate::core::state::{AppState, Focus};
use crate::ui::input::{get_autocomplete_items, is_command, resolve_emoji_shortcuts};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, stdout, Stdout};
use thiserror::Error;
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};

#[derive(Error, Debug)]
pub enum UiError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("Event channel closed")]
    ChannelClosed,
}

pub struct TerminalUi {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    app_state: AppState,
    event_bus: EventBus,
}

impl TerminalUi {
    pub fn new(app_state: AppState, event_bus: EventBus) -> Result<Self, UiError> {
        enable_raw_mode()?;
        let mut stdout = stdout();
        execute!(stdout, EnterAlternateScreen, event::EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;

        Ok(Self {
            terminal,
            app_state,
            event_bus,
        })
    }

    pub fn cleanup(&mut self) -> Result<(), UiError> {
        disable_raw_mode()?;
        execute!(
            self.terminal.backend_mut(),
            event::DisableMouseCapture,
            LeaveAlternateScreen
        )?;
        self.terminal.show_cursor()?;
        Ok(())
    }

    pub async fn run(&mut self) -> Result<(), UiError> {
        let mut rx = self.event_bus.subscribe();
        let (input_tx, mut input_rx) = mpsc::channel::<crossterm::event::KeyEvent>(64);
        let (mouse_tx, mut mouse_rx) = mpsc::channel::<crossterm::event::MouseEvent>(64);

        // Input reader thread - captures keys and mouse
        std::thread::spawn(move || loop {
            if event::poll(Duration::from_millis(16)).unwrap_or(false) {
                match event::read() {
                    Ok(Event::Key(key)) => {
                        if key.kind == KeyEventKind::Press {
                            if input_tx.blocking_send(key).is_err() { break; }
                        }
                    }
                    Ok(Event::Mouse(mouse)) => {
                        if mouse_tx.blocking_send(mouse).is_err() { break; }
                    }
                    _ => {}
                }
            }
        });

        let mut ticker = interval(Duration::from_millis(33)); // ~30fps
        let mut tick_count: u64 = 0;

        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    tick_count = tick_count.wrapping_add(1);
                    // Cleanup old notifications every ~2 seconds
                    if tick_count % 60 == 0 {
                        let mut state = self.app_state.write().await;
                        state.cleanup_notifications();
                    }
                    let state = self.app_state.read().await;
                    self.terminal.draw(|f| layout::draw(f, &state, tick_count))?;
                }
                Some(key) = input_rx.recv() => {
                    let should_break = self.handle_key(key).await;
                    if should_break { break; }
                }
                Some(mouse) = mouse_rx.recv() => {
                    self.handle_mouse(mouse).await;
                }
                Ok(event) = rx.recv() => {
                    match event {
                        SystemEvent::Shutdown => break,
                        _ => {}
                    }
                }
            }
        }

        self.cleanup()?;
        Ok(())
    }

    async fn handle_key(&mut self, key: crossterm::event::KeyEvent) -> bool {
        let mut state = self.app_state.write().await;

        // Onboarding flow
        if state.onboarding.is_some() {
            return self.handle_onboarding_key(&mut state, key).await;
        }

        // Settings flow
        if state.settings.is_some() {
            return self.handle_settings_key(&mut state, key).await;
        }

        // Global shortcuts
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let _ = self.event_bus.send(SystemEvent::Shutdown);
                return true;
            }
            KeyCode::Char('k') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if state.focus == Focus::CommandPalette {
                    state.focus = Focus::Input;
                    state.input.show_autocomplete = false;
                } else {
                    state.focus = Focus::CommandPalette;
                    state.input.clear();
                }
                return false;
            }
            KeyCode::Tab => {
                state.focus = match state.focus {
                    Focus::Sidebar => Focus::Messages,
                    Focus::Messages => Focus::UserList,
                    Focus::UserList => Focus::Input,
                    Focus::Input => Focus::Sidebar,
                    Focus::CommandPalette => Focus::Input,
                };
                return false;
            }
            KeyCode::Esc => {
                if state.focus == Focus::CommandPalette {
                    state.focus = Focus::Input;
                    state.input.show_autocomplete = false;
                    return false;
                }
                if state.focus == Focus::Input {
                    state.focus = Focus::Sidebar;
                    return false;
                }
                if state.focus == Focus::UserList {
                    state.focus = Focus::Messages;
                    return false;
                }
                return false;
            }
            _ => {}
        }

        // Command palette
        if state.focus == Focus::CommandPalette {
            match key.code {
                KeyCode::Esc => {
                    state.focus = Focus::Input;
                    state.input.clear();
                    return false;
                }
                KeyCode::Enter => {
                    let text = state.input.text();
                    if !text.is_empty() {
                        state.input.push_history();
                        let text_clone = text.clone();
                        state.input.clear();
                        state.focus = Focus::Input;
                        drop(state);
                        let _ = self.event_bus.send(SystemEvent::Ui(UiAction::ExecuteCommand {
                            command: text_clone,
                        }));
                    }
                    return false;
                }
                KeyCode::Up => { state.input.history_up(); return false; }
                KeyCode::Down => { state.input.history_down(); return false; }
                KeyCode::Char(c) => {
                    state.input.insert_char(c);
                    let items = get_autocomplete_items(&state.input);
                    state.input.autocomplete_items = items;
                    state.input.show_autocomplete = !state.input.autocomplete_items.is_empty();
                    return false;
                }
                KeyCode::Backspace => {
                    state.input.delete_char();
                    return false;
                }
                _ => return false,
            }
        }

        // Sidebar
        if state.focus == Focus::Sidebar {
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    state.sidebar.selected_index = state.sidebar.selected_index.saturating_sub(1);
                    return false;
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    let max_idx = 3 + state.rooms.len() + 2 + state.dms.len(); // headers + rooms + dm headers + dms
                    if state.sidebar.selected_index < max_idx {
                        state.sidebar.selected_index += 1;
                    }
                    return false;
                }
                KeyCode::Enter => {
                    let idx = state.sidebar.selected_index;
                    let room_count = state.rooms.len();
                    let dm_count = state.dms.len();
                    // Sidebar items: 0=header, 1=separator, 2=CHANNELS label, 3..rooms, then separator+DMs label, then DMs
                    let rooms_start = 3;
                    let dms_start = rooms_start + room_count + 2; // +2 for separator and DMs label

                    if idx >= rooms_start && idx < rooms_start + room_count {
                        let room_offset = idx - rooms_start;
                        let mut sorted_rooms: Vec<_> = state.rooms.keys().copied().collect();
                        sorted_rooms.sort_by(|a, b| {
                            let a_time = state.last_message_times.get(&a.0.to_string()).copied().unwrap_or(0);
                            let b_time = state.last_message_times.get(&b.0.to_string()).copied().unwrap_or(0);
                            b_time.cmp(&a_time)
                        });
                        if let Some(room_id) = sorted_rooms.get(room_offset) {
                            let room_id = *room_id;
                            state.active_view = Some(crate::core::state::ActiveView::Room(room_id));
                            state.message_scroll.scroll_to_bottom();
                            state.focus = Focus::Input;
                            let channel_id = room_id.0.to_string();
                            drop(state);
                            let _ = self.event_bus.send(SystemEvent::Ui(UiAction::LoadMessages { channel_id }));
                        }
                    } else if idx >= dms_start && idx < dms_start + dm_count {
                        let dm_offset = idx - dms_start;
                        let mut sorted_dms: Vec<_> = state.dms.keys().copied().collect();
                        sorted_dms.sort_by(|a, b| {
                            let a_time = state.last_message_times.get(&a.0.to_string()).copied().unwrap_or(0);
                            let b_time = state.last_message_times.get(&b.0.to_string()).copied().unwrap_or(0);
                            b_time.cmp(&a_time)
                        });
                        if let Some(dm_id) = sorted_dms.get(dm_offset) {
                            let dm_id = *dm_id;
                            state.active_view = Some(crate::core::state::ActiveView::Dm(dm_id));
                            state.message_scroll.scroll_to_bottom();
                            state.focus = Focus::Input;
                            let channel_id = dm_id.0.to_string();
                            drop(state);
                            let _ = self.event_bus.send(SystemEvent::Ui(UiAction::LoadMessages { channel_id }));
                        }
                    }
                    return false;
                }
                KeyCode::Right | KeyCode::Char('l') => { state.focus = Focus::Input; return false; }
                KeyCode::Left => { state.focus = Focus::UserList; return false; }
                _ => return false,
            }
        }

        // Messages
        if state.focus == Focus::Messages {
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => { state.message_scroll.scroll_up(3); return false; }
                KeyCode::Down | KeyCode::Char('j') => { state.message_scroll.scroll_down(3); return false; }
                KeyCode::PageUp => { state.message_scroll.scroll_up(20); return false; }
                KeyCode::PageDown => { state.message_scroll.scroll_down(20); return false; }
                KeyCode::Home | KeyCode::Char('g') => { state.message_scroll.scroll_to_top(); return false; }
                KeyCode::End | KeyCode::Char('G') => { state.message_scroll.scroll_to_bottom(); return false; }
                KeyCode::Right | KeyCode::Char('l') => { state.focus = Focus::Input; return false; }
                KeyCode::Left | KeyCode::Char('h') => { state.focus = Focus::Sidebar; return false; }
                _ => return false,
            }
        }

        // User list
        if state.focus == Focus::UserList {
            match key.code {
                KeyCode::Left | KeyCode::Char('h') => { state.focus = Focus::Messages; return false; }
                KeyCode::Right | KeyCode::Char('l') => { state.focus = Focus::Input; return false; }
                KeyCode::Up | KeyCode::Char('k') => { state.focus = Focus::Sidebar; return false; }
                _ => return false,
            }
        }

        // Input
        if state.focus == Focus::Input {
            if state.input.show_autocomplete && !state.input.autocomplete_items.is_empty() {
                match key.code {
                    KeyCode::Up => {
                        let idx = state.input.autocomplete_index.unwrap_or(0);
                        if idx > 0 { state.input.autocomplete_index = Some(idx - 1); }
                        return false;
                    }
                    KeyCode::Down => {
                        let idx = state.input.autocomplete_index.unwrap_or(0);
                        if idx + 1 < state.input.autocomplete_items.len() {
                            state.input.autocomplete_index = Some(idx + 1);
                        }
                        return false;
                    }
                    KeyCode::Tab | KeyCode::Enter => {
                        let cmd = state.input.autocomplete_items
                            .get(state.input.autocomplete_index.unwrap_or(0))
                            .and_then(|item| item.split(" - ").next().map(|s| s.trim().to_string()));
                        if let Some(cmd) = cmd { state.input.set_text(format!("{} ", cmd)); }
                        state.input.show_autocomplete = false;
                        return false;
                    }
                    KeyCode::Esc => { state.input.show_autocomplete = false; return false; }
                    _ => {}
                }
            }

            match key.code {
                KeyCode::Enter => {
                    let text = state.input.text();
                    if text.is_empty() { return false; }
                    let resolved = resolve_emoji_shortcuts(&text);
                    state.input.push_history();
                    state.input.clear();
                    state.input.show_autocomplete = false;
                    let resolved_clone = resolved.clone();
                    let active_view = state.active_view.clone();
                    drop(state);
                    if is_command(&resolved_clone) {
                        let _ = self.event_bus.send(SystemEvent::Ui(UiAction::ExecuteCommand { command: resolved_clone }));
                    } else if let Some(view) = active_view {
                        match view {
                            crate::core::state::ActiveView::Room(room_id) => {
                                let _ = self.event_bus.send(SystemEvent::Ui(UiAction::SendMessage { room_id, content: resolved_clone }));
                            }
                            crate::core::state::ActiveView::Dm(dm_id) => {
                                let _ = self.event_bus.send(SystemEvent::Ui(UiAction::SendDirectMessage { dm_id, content: resolved_clone }));
                            }
                            _ => {}
                        }
                    }
                    return false;
                }
                KeyCode::Char(c) if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    match c {
                        'a' => { state.input.move_cursor_home(); return false; }
                        'e' => { state.input.move_cursor_end(); return false; }
                        'u' => { state.input.clear(); state.input.show_autocomplete = false; return false; }
                        _ => return false,
                    }
                }
                KeyCode::Char(c) => {
                    state.input.insert_char(c);
                    let text = state.input.text();
                    if text.starts_with('/') || text.ends_with(':') || text.contains('@') {
                        let items = get_autocomplete_items(&state.input);
                        state.input.autocomplete_items = items;
                        state.input.show_autocomplete = !state.input.autocomplete_items.is_empty();
                        state.input.autocomplete_index = Some(0);
                    } else {
                        state.input.show_autocomplete = false;
                    }
                    return false;
                }
                KeyCode::Backspace => {
                    state.input.delete_char();
                    let text = state.input.text();
                    if text.starts_with('/') || text.ends_with(':') {
                        let items = get_autocomplete_items(&state.input);
                        state.input.autocomplete_items = items;
                        state.input.show_autocomplete = !state.input.autocomplete_items.is_empty();
                    } else {
                        state.input.show_autocomplete = false;
                    }
                    return false;
                }
                KeyCode::Delete => { state.input.delete_char_forward(); return false; }
                KeyCode::Left => {
                    if state.input.cursor == 0 {
                        state.focus = Focus::Messages;
                    } else {
                        state.input.move_cursor_left();
                    }
                    return false;
                }
                KeyCode::Right => {
                    if state.input.cursor >= state.input.buffer.len() {
                        state.focus = Focus::UserList;
                    } else {
                        state.input.move_cursor_right();
                    }
                    return false;
                }
                KeyCode::Home => { state.input.move_cursor_home(); return false; }
                KeyCode::End => { state.input.move_cursor_end(); return false; }
                KeyCode::Up => { state.input.history_up(); return false; }
                KeyCode::Down => { state.input.history_down(); return false; }
                KeyCode::PageUp => { state.message_scroll.scroll_up(10); return false; }
                KeyCode::PageDown => { state.message_scroll.scroll_down(10); return false; }
                KeyCode::Esc => { state.focus = Focus::Sidebar; return false; }
                _ => return false,
            }
        }

        false
    }

    async fn handle_onboarding_key(
        &self,
        state: &mut crate::core::state::AppStateData,
        key: crossterm::event::KeyEvent,
    ) -> bool {
        use crate::core::state::COLOR_PRESETS;

        let ob = state.onboarding.as_mut().unwrap();

        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let _ = self.event_bus.send(SystemEvent::Shutdown);
                return true;
            }
            KeyCode::Esc => {
                if ob.editing {
                    ob.editing = false;
                    ob.input_buffer.clear();
                }
                return false;
            }
            KeyCode::Up => {
                if !ob.editing {
                    ob.selected_field = ob.selected_field.saturating_sub(1);
                }
                return false;
            }
            KeyCode::Down => {
                if !ob.editing {
                    ob.selected_field = (ob.selected_field + 1).min(3);
                }
                return false;
            }
            KeyCode::Left => {
                if !ob.editing && ob.selected_field == 2 {
                    // Cycle color presets left
                    ob.color_preset_index = if ob.color_preset_index == 0 {
                        COLOR_PRESETS.len() - 1
                    } else {
                        ob.color_preset_index - 1
                    };
                    ob.color = COLOR_PRESETS[ob.color_preset_index].0.to_string();
                }
                return false;
            }
            KeyCode::Right => {
                if !ob.editing && ob.selected_field == 2 {
                    // Cycle color presets right
                    ob.color_preset_index = (ob.color_preset_index + 1) % COLOR_PRESETS.len();
                    ob.color = COLOR_PRESETS[ob.color_preset_index].0.to_string();
                }
                return false;
            }
            KeyCode::Enter => {
                if ob.selected_field == 3 {
                    // Confirm with validation
                    if ob.username.trim().is_empty() { ob.username = "user_local".to_string(); }
                    // Validate username: alphanumeric + underscores, 3-20 chars
                    let clean_username: String = ob.username.chars()
                        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .take(20)
                        .collect();
                    if clean_username.len() < 3 {
                        state.add_notification("Username must be at least 3 characters".to_string());
                        return false;
                    }
                    ob.username = clean_username;
                    if ob.display_name.trim().is_empty() { ob.display_name = ob.username.clone(); }
                    if !ob.color.starts_with('#') || ob.color.len() != 7 { ob.color = "#7A5CFF".to_string(); }
                    state.user.username = ob.username.clone();
                    state.user.display_name = ob.display_name.clone();
                    state.user.color = ob.color.clone();
                    if let Err(e) = state.user.save() { tracing::error!("Failed to save profile: {}", e); }
                    state.onboarding = None;
                    return false;
                }
                if ob.editing {
                    // Finish editing
                    ob.editing = false;
                    match ob.selected_field {
                        0 => { ob.username = ob.input_buffer.clone(); }
                        1 => { ob.display_name = ob.input_buffer.clone(); }
                        2 => {
                            let c = ob.input_buffer.trim().to_string();
                            let hex = c.trim_start_matches('#');
                            if hex.len() == 6 && hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
                                ob.color = if c.starts_with('#') { c } else { format!("#{}", c) };
                                // Update preset index if it matches
                                if let Some(idx) = COLOR_PRESETS.iter().position(|(h, _)| *h == ob.color) {
                                    ob.color_preset_index = idx;
                                }
                            }
                            // Invalid hex keeps previous color
                        }
                        _ => {}
                    }
                    ob.input_buffer.clear();
                } else {
                    // Start editing
                    ob.editing = true;
                    ob.input_buffer = match ob.selected_field {
                        0 => ob.username.clone(),
                        1 => ob.display_name.clone(),
                        2 => ob.color.clone(),
                        _ => String::new(),
                    };
                }
                return false;
            }
            KeyCode::Char(c) if ob.editing => {
                ob.input_buffer.push(c);
                return false;
            }
            KeyCode::Backspace if ob.editing => {
                ob.input_buffer.pop();
                return false;
            }
            _ => {}
        }
        false
    }

    async fn handle_mouse(&self, mouse: crossterm::event::MouseEvent) {
        let mut state = self.app_state.write().await;

        // Skip mouse events during onboarding
        if state.onboarding.is_some() {
            return;
        }

        match mouse.kind {
            MouseEventKind::ScrollUp => {
                state.message_scroll.scroll_up(3);
            }
            MouseEventKind::ScrollDown => {
                state.message_scroll.scroll_down(3);
            }
            MouseEventKind::Down(MouseButton::Left) => {
                let col = mouse.column;
                let row = mouse.row;
                if let Ok(size) = self.terminal.size() {
                    let sidebar_width = size.width * 20 / 100;
                    let users_start = size.width - (size.width * 20 / 100);

                    if col < sidebar_width {
                        state.focus = Focus::Sidebar;
                    } else if col >= users_start {
                        state.focus = Focus::UserList;
                    } else if row == 0 {
                        // Status bar
                    } else if row >= size.height - 3 {
                        state.focus = Focus::Input;
                    } else {
                        state.focus = Focus::Messages;
                    }
                }
            }
            _ => {}
        }
    }

    async fn handle_settings_key(
        &self,
        state: &mut crate::core::state::AppStateData,
        key: crossterm::event::KeyEvent,
    ) -> bool {
        use crate::core::state::COLOR_PRESETS;

        let sb = state.settings.as_mut().unwrap();

        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let _ = self.event_bus.send(SystemEvent::Shutdown);
                return true;
            }
            KeyCode::Esc => {
                if sb.editing {
                    sb.editing = false;
                    sb.input_buffer.clear();
                } else {
                    state.settings = None;
                }
                return false;
            }
            KeyCode::Up => {
                if !sb.editing { sb.selected_field = sb.selected_field.saturating_sub(1); }
                return false;
            }
            KeyCode::Down => {
                if !sb.editing { sb.selected_field = (sb.selected_field + 1).min(5); }
                return false;
            }
            KeyCode::Left => {
                if !sb.editing && sb.selected_field == 2 {
                    sb.color_preset_index = if sb.color_preset_index == 0 { COLOR_PRESETS.len() - 1 } else { sb.color_preset_index - 1 };
                    sb.color = COLOR_PRESETS[sb.color_preset_index].0.to_string();
                }
                return false;
            }
            KeyCode::Right => {
                if !sb.editing && sb.selected_field == 2 {
                    sb.color_preset_index = (sb.color_preset_index + 1) % COLOR_PRESETS.len();
                    sb.color = COLOR_PRESETS[sb.color_preset_index].0.to_string();
                }
                return false;
            }
            KeyCode::Enter => {
                match sb.selected_field {
                    4 => {
                        // Save
                        state.user.username = sb.username.clone();
                        state.user.display_name = sb.display_name.clone();
                        state.user.color = sb.color.clone();
                        state.user.status = if sb.status.is_empty() { None } else { Some(sb.status.clone()) };
                        if let Err(e) = state.user.save() { tracing::error!("Failed to save: {}", e); }
                        state.settings = None;
                        state.add_notification("Settings saved!".to_string());
                    }
                    5 => {
                        // Cancel
                        state.settings = None;
                    }
                    _ => {
                        if sb.editing {
                            sb.editing = false;
                            match sb.selected_field {
                                0 => { sb.username = sb.input_buffer.clone(); }
                                1 => { sb.display_name = sb.input_buffer.clone(); }
                                2 => {
                                    let c = sb.input_buffer.trim().to_string();
                                    let hex = c.trim_start_matches('#');
                                    if hex.len() == 6 && hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
                                        sb.color = if c.starts_with('#') { c } else { format!("#{}", c) };
                                        if let Some(idx) = COLOR_PRESETS.iter().position(|(h, _)| *h == sb.color) {
                                            sb.color_preset_index = idx;
                                        }
                                    }
                                }
                                3 => { sb.status = sb.input_buffer.clone(); }
                                _ => {}
                            }
                            sb.input_buffer.clear();
                        } else {
                            sb.editing = true;
                            sb.input_buffer = match sb.selected_field {
                                0 => sb.username.clone(),
                                1 => sb.display_name.clone(),
                                2 => sb.color.clone(),
                                3 => sb.status.clone(),
                                _ => String::new(),
                            };
                        }
                    }
                }
                return false;
            }
            KeyCode::Char(c) if sb.editing => { sb.input_buffer.push(c); return false; }
            KeyCode::Backspace if sb.editing => { sb.input_buffer.pop(); return false; }
            _ => {}
        }
        false
    }
}
