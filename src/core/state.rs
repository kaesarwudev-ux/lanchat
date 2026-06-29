use crate::core::{DmId, PeerId, RoomId};
use crate::dms::DmConversation;
use crate::rooms::Room;
use crate::users::{Identity, PeerInfo, UserProfile};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    Messages,
    Input,
    UserList,
    CommandPalette,
}

impl Default for Focus {
    fn default() -> Self {
        Self::Input
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveView {
    Room(RoomId),
    Dm(DmId),
    Settings,
}

impl ActiveView {
    pub fn channel_id_str(&self) -> String {
        match self {
            ActiveView::Room(id) => id.0.to_string(),
            ActiveView::Dm(id) => id.0.to_string(),
            ActiveView::Settings => "settings".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct InputState {
    pub buffer: Vec<char>,
    pub cursor: usize,
    pub history: Vec<String>,
    pub history_index: Option<usize>,
    pub saved_input: String,
    pub autocomplete_items: Vec<String>,
    pub autocomplete_index: Option<usize>,
    pub show_autocomplete: bool,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            buffer: Vec::new(),
            cursor: 0,
            history: Vec::new(),
            history_index: None,
            saved_input: String::new(),
            autocomplete_items: Vec::new(),
            autocomplete_index: None,
            show_autocomplete: false,
        }
    }
}

impl InputState {
    pub fn insert_char(&mut self, c: char) {
        self.buffer.insert(self.cursor, c);
        self.cursor += 1;
    }

    pub fn delete_char(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.buffer.remove(self.cursor);
        }
    }

    pub fn delete_char_forward(&mut self) {
        if self.cursor < self.buffer.len() {
            self.buffer.remove(self.cursor);
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        if self.cursor < self.buffer.len() {
            self.cursor += 1;
        }
    }

    pub fn move_cursor_home(&mut self) {
        self.cursor = 0;
    }

    pub fn move_cursor_end(&mut self) {
        self.cursor = self.buffer.len();
    }

    pub fn text(&self) -> String {
        self.buffer.iter().collect()
    }

    pub fn set_text(&mut self, text: String) {
        self.cursor = text.len();
        self.buffer = text.chars().collect();
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
        self.cursor = 0;
        self.show_autocomplete = false;
    }

    pub fn push_history(&mut self) {
        let text = self.text();
        if !text.trim().is_empty() {
            self.history.push(text);
        }
        self.history_index = None;
    }

    pub fn history_up(&mut self) {
        if self.history.is_empty() {
            return;
        }
        if self.history_index.is_none() {
            self.saved_input = self.text();
        }
        let idx = self.history_index.unwrap_or(self.history.len());
        if idx > 0 {
            self.history_index = Some(idx - 1);
            self.set_text(self.history[idx - 1].clone());
        }
    }

    pub fn history_down(&mut self) {
        if let Some(idx) = self.history_index {
            if idx + 1 < self.history.len() {
                self.history_index = Some(idx + 1);
                self.set_text(self.history[idx + 1].clone());
            } else {
                self.history_index = None;
                self.set_text(self.saved_input.clone());
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ScrollState {
    pub offset: usize,
    pub max_offset: usize,
}

impl ScrollState {
    pub fn scroll_up(&mut self, amount: usize) {
        self.offset = self.offset.saturating_add(amount);
    }

    pub fn scroll_down(&mut self, amount: usize) {
        self.offset = self.offset.saturating_sub(amount);
    }

    pub fn scroll_to_bottom(&mut self) {
        self.offset = 0;
    }

    pub fn scroll_to_top(&mut self) {
        self.offset = self.max_offset;
    }
}

#[derive(Debug, Clone)]
pub struct SidebarState {
    pub selected_index: usize,
    pub categories: Vec<SidebarCategory>,
    pub expanded_categories: Vec<usize>,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            selected_index: 0,
            categories: vec![
                SidebarCategory::Rooms,
                SidebarCategory::DirectMessages,
            ],
            expanded_categories: vec![0, 1],
        }
    }
}

#[derive(Debug, Clone)]
pub enum SidebarCategory {
    Rooms,
    DirectMessages,
}

#[derive(Debug, Clone, Default)]
pub struct UiState {
    pub compact_mode: bool,
    pub show_timestamps: bool,
    pub show_offline_users: bool,
}

#[derive(Debug, Clone)]
pub struct Notification {
    pub id: uuid::Uuid,
    pub message: String,
    pub timestamp: i64,
    pub read: bool,
}

#[derive(Debug, Clone)]
pub struct TypingIndicator {
    pub peer_id: PeerId,
    pub room_id: crate::core::RoomId,
    pub started_at: i64,
}

#[derive(Debug, Clone)]
pub struct SettingsState {
    pub selected_field: usize, // 0=username, 1=display_name, 2=color, 3=status, 4=save, 5=cancel
    pub editing: bool,
    pub username: String,
    pub display_name: String,
    pub color: String,
    pub status: String,
    pub color_preset_index: usize,
    pub input_buffer: String,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            selected_field: 0,
            editing: false,
            username: String::new(),
            display_name: String::new(),
            color: "#7A5CFF".to_string(),
            status: String::new(),
            color_preset_index: 0,
            input_buffer: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct OnboardingState {
    pub selected_field: usize, // 0=username, 1=display_name, 2=color, 3=confirm
    pub editing: bool,
    pub username: String,
    pub display_name: String,
    pub color: String,
    pub color_preset_index: usize,
    pub input_buffer: String,
}

pub const COLOR_PRESETS: &[(&str, &str)] = &[
    ("#7A5CFF", "Purple"),
    ("#FF6B6B", "Red"),
    ("#4ECDC4", "Teal"),
    ("#FFD93D", "Yellow"),
    ("#6C5CE7", "Indigo"),
    ("#00B894", "Green"),
    ("#FD79A8", "Pink"),
    ("#FDCB6E", "Gold"),
    ("#E17055", "Orange"),
    ("#0984E3", "Blue"),
];

impl Default for OnboardingState {
    fn default() -> Self {
        Self {
            selected_field: 0,
            editing: false,
            username: String::new(),
            display_name: String::new(),
            color: "#7A5CFF".to_string(),
            color_preset_index: 0,
            input_buffer: String::new(),
        }
    }
}

pub struct AppStateData {
    pub identity: Identity,
    pub user: UserProfile,
    pub peers: HashMap<PeerId, PeerInfo>,
    pub rooms: HashMap<RoomId, Room>,
    pub dms: HashMap<DmId, DmConversation>,
    pub active_view: Option<ActiveView>,
    pub focus: Focus,
    pub input: InputState,
    pub message_scroll: ScrollState,
    pub sidebar: SidebarState,
    pub ui_state: UiState,
    pub notifications: Vec<Notification>,
    pub typing_indicators: Vec<TypingIndicator>,
    pub room_unread_counts: HashMap<RoomId, usize>,
    pub dm_unread_counts: HashMap<DmId, usize>,
    pub favorite_rooms: Vec<RoomId>,
    pub favorites: Vec<crate::core::RoomId>,
    pub room_categories: HashMap<String, Vec<RoomId>>,
    pub message_cache: HashMap<String, Vec<crate::storage::Message>>,
    pub onboarding: Option<OnboardingState>,
    pub settings: Option<SettingsState>,
    pub last_message_times: HashMap<String, i64>,
}

pub type AppState = Arc<RwLock<AppStateData>>;

impl AppStateData {
    pub fn new(identity: Identity, user: UserProfile) -> Self {
        Self {
            identity,
            user,
            peers: HashMap::new(),
            rooms: HashMap::new(),
            dms: HashMap::new(),
            active_view: None,
            focus: Focus::Input,
            input: InputState::default(),
            message_scroll: ScrollState::default(),
            sidebar: SidebarState::default(),
            ui_state: UiState {
                compact_mode: false,
                show_timestamps: true,
                show_offline_users: true,
            },
            notifications: Vec::new(),
            typing_indicators: Vec::new(),
            room_unread_counts: HashMap::new(),
            dm_unread_counts: HashMap::new(),
            favorite_rooms: Vec::new(),
            favorites: Vec::new(),
            room_categories: HashMap::new(),
            message_cache: HashMap::new(),
            onboarding: None,
            settings: None,
            last_message_times: HashMap::new(),
        }
    }

    pub fn current_channel_id(&self) -> Option<String> {
        self.active_view.as_ref().map(|v| v.channel_id_str())
    }

    pub fn current_messages(&self) -> Vec<crate::storage::Message> {
        if let Some(channel_id) = self.current_channel_id() {
            self.message_cache
                .get(&channel_id)
                .cloned()
                .unwrap_or_default()
        } else {
            Vec::new()
        }
    }

    pub fn add_notification(&mut self, msg: String) {
        self.notifications.push(Notification {
            id: uuid::Uuid::new_v4(),
            message: msg,
            timestamp: chrono::Utc::now().timestamp(),
            read: false,
        });
    }

    pub fn cleanup_notifications(&mut self) {
        let now = chrono::Utc::now().timestamp();
        self.notifications.retain(|n| (now - n.timestamp) < 3);
    }

    pub fn unread_count(&self) -> usize {
        self.notifications.len()
    }
}
