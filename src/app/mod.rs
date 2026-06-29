use crate::core::events::{EventBus, NetworkEvent, StateChangeEvent, SystemEvent, UiAction};
use crate::core::protocol::Packet;
use crate::core::state::AppState;
use crate::core::{MessageId, RoomId};
use crate::database::Database;
use crate::storage::{EncryptionKey, Message};
use crate::users::{PeerInfo, PresenceState};
use chrono::Utc;

pub struct App {
    pub state: AppState,
    pub database: Database,
    pub event_bus: EventBus,
    pub encryption_key: EncryptionKey,
    pub signing_key: ed25519_dalek::SigningKey,
    pub packet_tx: Option<tokio::sync::mpsc::Sender<Packet>>,
}

impl App {
    pub fn new(
        state: crate::core::state::AppStateData,
        database: Database,
        event_bus: EventBus,
        signing_key: ed25519_dalek::SigningKey,
    ) -> Self {
        let encryption_key = EncryptionKey::from_peer_id(&state.identity.peer_id);
        let state = std::sync::Arc::new(tokio::sync::RwLock::new(state));
        Self {
            state,
            database,
            event_bus,
            encryption_key,
            signing_key,
            packet_tx: None,
        }
    }

    pub async fn run(self) {
        let mut rx = self.event_bus.subscribe();

        loop {
            match rx.recv().await {
                Ok(event) => match event {
                    SystemEvent::Shutdown => {
                        tracing::info!("App shutting down");
                        break;
                    }
                    SystemEvent::Network(network_event) => {
                        self.handle_network_event(network_event).await;
                    }
                    SystemEvent::Ui(ui_action) => {
                        self.handle_ui_action(ui_action).await;
                    }
                    SystemEvent::StateChanged(state_change) => {
                        self.handle_state_change(state_change).await;
                    }
                },
                Err(e) => {
                    tracing::error!("Event bus error: {}", e);
                    break;
                }
            }
        }
    }

    async fn handle_network_event(&self, event: NetworkEvent) {
        match event {
            NetworkEvent::PeerDiscovered(peer_info) => {
                tracing::info!("Peer discovered: {} ({})", peer_info.display_name, peer_info.peer_id);

                // Persist to database
                if let Err(e) = self.database.insert_or_update_peer(&peer_info) {
                    tracing::error!("Failed to persist peer: {}", e);
                }

                // Update in-memory state
                let mut state = self.state.write().await;
                state.peers.insert(peer_info.peer_id, peer_info.clone());

                // Check for newer version from peer
                if peer_info.app_version > crate::core::APP_VERSION.to_string() {
                    state.add_notification(format!(
                        "Update available! Peer has v{}, you have v{}",
                        peer_info.app_version, crate::core::APP_VERSION
                    ));
                }

                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::PeerUpdated(peer_info),
                ));
            }
            NetworkEvent::PacketReceived(packet) => {
                self.handle_incoming_packet(packet).await;
            }
            NetworkEvent::PeerConnected(peer_id) => {
                tracing::info!("Peer connected: {}", peer_id);
            }
            NetworkEvent::PeerDisconnected(peer_id) => {
                tracing::info!("Peer disconnected: {}", peer_id);
                let mut state = self.state.write().await;
                if let Some(peer) = state.peers.get_mut(&peer_id) {
                    peer.presence = crate::users::PresenceState::Offline;
                }
            }
            NetworkEvent::PeerPresenceChanged { peer_id, presence } => {
                let mut state = self.state.write().await;
                if let Some(peer) = state.peers.get_mut(&peer_id) {
                    peer.presence = presence;
                }
            }
        }
    }

    async fn handle_incoming_packet(&self, packet: crate::core::protocol::Packet) {
        use crate::core::protocol::Payload;

        match &packet.payload {
            Payload::ChatMessage(msg_payload) => {
                let message = Message {
                    id: msg_payload.message_id,
                    author_id: packet.sender,
                    content: msg_payload.content.clone(),
                    timestamp: packet.timestamp.0.timestamp(),
                    is_delivered: true,
                    is_edited: false,
                    is_deleted: false,
                    reply_to: None,
                };

                let channel_id = msg_payload.channel_id.0.to_string();

                // Encrypt and persist to database
                let encrypted = message.encrypted(&self.encryption_key);
                if let Err(e) = self.database.insert_message(&encrypted, &channel_id) {
                    tracing::error!("Failed to persist message: {}", e);
                }

                // Update in-memory cache
                let mut state = self.state.write().await;
                state.message_cache
                    .entry(channel_id.clone())
                    .or_insert_with(Vec::new)
                    .push(message.clone());
                state.last_message_times.insert(channel_id.clone(), message.timestamp);

                // Update unread count if not viewing this channel
                if state.current_channel_id() != Some(channel_id.clone()) {
                    if let Ok(room_id) = uuid::Uuid::parse_str(&channel_id) {
                        let room_id = RoomId(room_id);
                        *state.room_unread_counts.entry(room_id).or_insert(0) += 1;
                    }
                }

                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::NewMessage(message),
                ));
            }
            Payload::PresenceUpdate(presence_payload) => {
                let mut state = self.state.write().await;
                if let Some(peer) = state.peers.get_mut(&packet.sender) {
                    peer.presence = presence_payload.status.clone();
                }
            }
            Payload::TypingIndicator(typing_payload) => {
                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::TypingIndicator {
                        peer_id: packet.sender,
                        channel_id: typing_payload.channel_id.0.to_string(),
                        is_typing: typing_payload.is_typing,
                    },
                ));
            }
            Payload::Discovery(_) => {
                // Already handled in bridge task
            }
            Payload::Sync(sync_payload) => {
                // Handle sync response
                tracing::info!("Received sync from {}: {} messages", packet.sender, sync_payload.missing_messages.len());
                for msg in &sync_payload.missing_messages {
                    let channel_id = msg.id.0.to_string();
                    if let Err(e) = self.database.insert_message(msg, &channel_id) {
                        tracing::error!("Failed to sync message: {}", e);
                    }
                }
            }
        }
    }

    async fn handle_ui_action(&self, action: UiAction) {
        match action {
            UiAction::SendMessage { room_id, content } => {
                let message_id = MessageId(uuid::Uuid::new_v4());
                let now = Utc::now().timestamp();

                let state = self.state.read().await;
                let author_id = state.identity.peer_id;
                let channel_id = room_id.0.to_string();
                drop(state);

                let message = Message {
                    id: message_id,
                    author_id,
                    content: content.clone(),
                    timestamp: now,
                    is_delivered: false,
                    is_edited: false,
                    is_deleted: false,
                    reply_to: None,
                };

                // Encrypt and persist to database
                let encrypted = message.encrypted(&self.encryption_key);
                if let Err(e) = self.database.insert_message(&encrypted, &channel_id) {
                    tracing::error!("Failed to persist message: {}", e);
                }

                // Update in-memory cache (store decrypted)
                let mut state = self.state.write().await;
                state.message_cache
                    .entry(channel_id.clone())
                    .or_insert_with(Vec::new)
                    .push(message.clone());
                state.last_message_times.insert(channel_id, now);

                // Broadcast to network via TCP
                if let Some(ref tx) = self.packet_tx {
                    let state = self.state.read().await;
                    let peer_id = state.identity.peer_id;
                    drop(state);
                    if let Ok(packet) = crate::core::protocol::Packet::new_signed(
                        peer_id,
                        crate::core::protocol::Payload::ChatMessage(crate::core::protocol::ChatMessagePayload {
                            message_id,
                            channel_id: room_id,
                            content: content.clone(),
                        }),
                        &self.signing_key,
                    ) {
                        let _ = tx.send(packet).await;
                    }
                }

                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::NewMessage(message),
                ));
            }
            UiAction::SendDirectMessage { dm_id, content } => {
                let message_id = MessageId(uuid::Uuid::new_v4());
                let now = Utc::now().timestamp();

                let state = self.state.read().await;
                let author_id = state.identity.peer_id;
                let channel_id = dm_id.0.to_string();
                drop(state);

                let message = Message {
                    id: message_id,
                    author_id,
                    content: content.clone(),
                    timestamp: now,
                    is_delivered: false,
                    is_edited: false,
                    is_deleted: false,
                    reply_to: None,
                };

                let encrypted = message.encrypted(&self.encryption_key);
                if let Err(e) = self.database.insert_message(&encrypted, &channel_id) {
                    tracing::error!("Failed to persist DM: {}", e);
                }

                let mut state = self.state.write().await;
                state.message_cache
                    .entry(channel_id.clone())
                    .or_insert_with(Vec::new)
                    .push(message.clone());
                state.last_message_times.insert(channel_id, now);

                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::NewMessage(message),
                ));
            }
            UiAction::NavigateTo(view) => {
                let mut state = self.state.write().await;
                state.active_view = Some(view);
                state.message_scroll.scroll_to_bottom();
            }
            UiAction::ExecuteCommand { command } => {
                self.execute_command(&command).await;
            }
            UiAction::CreateRoom { name, description, is_public } => {
                // Check for duplicate room name
                {
                    let state = self.state.read().await;
                    if state.rooms.values().any(|r| r.name.eq_ignore_ascii_case(&name)) {
                        let mut state = self.state.write().await;
                        state.add_notification(format!("Room '{}' already exists", name));
                        return;
                    }
                }

                let room_id = RoomId(uuid::Uuid::new_v4());
                let invite_code = generate_invite_code();

                let state = self.state.read().await;
                let creator_id = state.identity.peer_id;
                let self_peer = PeerInfo {
                    peer_id: creator_id,
                    username: state.user.username.clone(),
                    display_name: state.user.display_name.clone(),
                    tcp_port: 0,
                    app_version: crate::core::APP_VERSION.to_string(),
                    last_seen: chrono::Utc::now().timestamp(),
                    presence: PresenceState::Online,
                };
                drop(state);

                // Ensure self exists in peers table (required for FK)
                let _ = self.database.insert_or_update_peer(&self_peer);

                if let Err(e) = self.database.create_room(
                    &room_id, &name, &description, "", &invite_code, &creator_id, is_public,
                ) {
                    tracing::error!("Failed to create room: {}", e);
                    return;
                }

                let mut state = self.state.write().await;
                let room = crate::rooms::Room {
                    room_id,
                    name: name.clone(),
                    description: Some(description),
                    topic: Some(String::new()),
                    creator_id: Some(crate::core::UserId(creator_id.0)),
                };
                state.rooms.insert(room_id, room);
                state.active_view = Some(crate::core::state::ActiveView::Room(room_id));
                state.add_notification(format!("Room '{}' created!", name));
                state.add_notification(format!("Invite code: {}", invite_code));
                state.add_notification("Share this code with others to join".to_string());

                // Post system message with invite code
                let system_msg = Message {
                    id: MessageId(uuid::Uuid::new_v4()),
                    author_id: creator_id,
                    content: format!("Room created. Invite code: {} — Share this to let others join.", invite_code),
                    timestamp: Utc::now().timestamp(),
                    is_delivered: true,
                    is_edited: false,
                    is_deleted: false,
                    reply_to: None,
                };
                let encrypted_sys = system_msg.encrypted(&self.encryption_key);
                let _ = self.database.insert_message(&encrypted_sys, &room_id.0.to_string());
                state.message_cache
                    .entry(room_id.0.to_string())
                    .or_insert_with(Vec::new)
                    .push(system_msg);

                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::RoomCreated { room_id, name },
                ));
            }
            UiAction::JoinRoom { invite_code } => {
                let room_id = match self.database.get_room_by_invite_code(&invite_code) {
                    Ok(Some(id)) => id,
                    Ok(None) => {
                        let mut state = self.state.write().await;
                        state.add_notification(format!("Room not found: {}", invite_code));
                        return;
                    }
                    Err(e) => {
                        tracing::error!("Failed to look up invite code: {}", e);
                        return;
                    }
                };

                let state = self.state.read().await;
                let peer_id = state.identity.peer_id;
                let self_peer = PeerInfo {
                    peer_id,
                    username: state.user.username.clone(),
                    display_name: state.user.display_name.clone(),
                    tcp_port: 0,
                    app_version: crate::core::APP_VERSION.to_string(),
                    last_seen: chrono::Utc::now().timestamp(),
                    presence: PresenceState::Online,
                };
                drop(state);

                let _ = self.database.insert_or_update_peer(&self_peer);

                if let Err(e) = self.database.join_room(&room_id, &peer_id) {
                    tracing::error!("Failed to join room: {}", e);
                }

                let mut state = self.state.write().await;
                if let Ok(rooms) = self.database.get_all_rooms() {
                    for (id, name, desc, topic, _, _is_public) in rooms {
                        state.rooms.entry(id).or_insert_with(|| crate::rooms::Room {
                            room_id: id,
                            name,
                            description: Some(desc),
                            topic: Some(topic),
                            creator_id: Some(crate::core::UserId(peer_id.0)),
                        });
                    }
                }
                state.active_view = Some(crate::core::state::ActiveView::Room(room_id));

                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::RoomJoined { room_id },
                ));
            }
            UiAction::LeaveRoom { room_id } => {
                let state = self.state.read().await;
                let peer_id = state.identity.peer_id;
                drop(state);

                if let Err(e) = self.database.leave_room(&room_id, &peer_id) {
                    tracing::error!("Failed to leave room: {}", e);
                }

                let mut state = self.state.write().await;
                state.rooms.remove(&room_id);
                if state.active_view == Some(crate::core::state::ActiveView::Room(room_id)) {
                    state.active_view = None;
                }

                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::RoomLeft { room_id },
                ));
            }
            UiAction::StartDm { peer_id } => {
                let state = self.state.read().await;
                let self_id = state.identity.peer_id;
                drop(state);

                // Check if DM already exists
                let dm_id = match self.database.get_dm_conversation(&self_id, &peer_id) {
                    Ok(Some(id)) => id,
                    Ok(None) => {
                        let new_id = crate::core::DmId(uuid::Uuid::new_v4());
                        if let Err(e) = self.database.create_dm_conversation(&new_id, &self_id, &peer_id) {
                            tracing::error!("Failed to create DM: {}", e);
                            return;
                        }
                        new_id
                    }
                    Err(e) => {
                        tracing::error!("Failed to lookup DM: {}", e);
                        return;
                    }
                };

                let mut state = self.state.write().await;
                state.dms.entry(dm_id).or_insert_with(|| crate::dms::DmConversation {
                    dm_id,
                    user_a: crate::core::UserId(self_id.0),
                    user_b: crate::core::UserId(peer_id.0),
                });
                state.active_view = Some(crate::core::state::ActiveView::Dm(dm_id));

                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::DmCreated { dm_id, peer_id },
                ));
            }
            UiAction::LoadMessages { channel_id } => {
                let messages: Vec<Message> = match self.database.get_messages(&channel_id, 500) {
                    Ok(msgs) => msgs.into_iter().map(|m| m.decrypted(&self.encryption_key)).collect(),
                    Err(e) => {
                        tracing::error!("Failed to load messages: {}", e);
                        return;
                    }
                };

                let mut state = self.state.write().await;
                state.message_cache.insert(channel_id.clone(), messages.clone());
                state.message_scroll.scroll_to_bottom();

                let _ = self.event_bus.send(SystemEvent::StateChanged(
                    StateChangeEvent::MessagesLoaded { channel_id, messages },
                ));
            }
            UiAction::ChangeNick { new_name } => {
                let mut state = self.state.write().await;
                state.user.display_name = new_name;
                if let Err(e) = state.user.save() {
                    tracing::error!("Failed to save profile: {}", e);
                }
            }
            UiAction::ChangeColor { color } => {
                let mut state = self.state.write().await;
                state.user.color = color;
                if let Err(e) = state.user.save() {
                    tracing::error!("Failed to save profile: {}", e);
                }
            }
            UiAction::SetStatus { status } => {
                let mut state = self.state.write().await;
                state.user.status = Some(status);
                if let Err(e) = state.user.save() {
                    tracing::error!("Failed to save profile: {}", e);
                }
            }
            UiAction::SearchMessages { query } => {
                match self.database.search_messages(&query, 50) {
                    Ok(results) => {
                        tracing::info!("Search results: {} messages found", results.len());
                        // TODO: Display search results in UI
                    }
                    Err(e) => {
                        tracing::error!("Search failed: {}", e);
                    }
                }
            }
            UiAction::AddFavorite { room_id } => {
                let state = self.state.read().await;
                let user_id = state.identity.peer_id.0.to_string();
                drop(state);

                let channel_id = room_id.0.to_string();
                if let Err(e) = self.database.add_favorite(&user_id, &channel_id) {
                    tracing::error!("Failed to add favorite: {}", e);
                }

                let mut state = self.state.write().await;
                if !state.favorites.contains(&room_id) {
                    state.favorites.push(room_id);
                }
            }
            UiAction::RemoveFavorite { room_id } => {
                let state = self.state.read().await;
                let user_id = state.identity.peer_id.0.to_string();
                drop(state);

                let channel_id = room_id.0.to_string();
                if let Err(e) = self.database.remove_favorite(&user_id, &channel_id) {
                    tracing::error!("Failed to remove favorite: {}", e);
                }

                let mut state = self.state.write().await;
                state.favorites.retain(|id| id != &room_id);
            }
            UiAction::ClearScreen => {
                // UI handles this directly
            }
            UiAction::ToggleCompact => {
                let mut state = self.state.write().await;
                state.ui_state.compact_mode = !state.ui_state.compact_mode;
            }
            UiAction::ToggleOfflineUsers => {
                let mut state = self.state.write().await;
                state.ui_state.show_offline_users = !state.ui_state.show_offline_users;
            }
            _ => {
                tracing::debug!("Unhandled UI action: {:?}", action);
            }
        }
    }

    async fn handle_state_change(&self, _change: StateChangeEvent) {
        // State changes are already reflected in the shared state
    }

    async fn execute_command(&self, input: &str) {
        use crate::core::commands::parse_command;

        match parse_command(input) {
            Ok(Some(cmd)) => match cmd {
                crate::core::commands::Command::Nick(name) => {
                    let _ = self.event_bus.send(SystemEvent::Ui(UiAction::ChangeNick {
                        new_name: name,
                    }));
                }
                crate::core::commands::Command::Join(code) => {
                    let _ = self.event_bus.send(SystemEvent::Ui(UiAction::JoinRoom {
                        invite_code: code,
                    }));
                }
                crate::core::commands::Command::Create { name, description, is_public } => {
                    let _ = self.event_bus.send(SystemEvent::Ui(UiAction::CreateRoom {
                        name,
                        description,
                        is_public,
                    }));
                }
                crate::core::commands::Command::Leave => {
                    let state = self.state.read().await;
                    if let Some(crate::core::state::ActiveView::Room(room_id)) = &state.active_view {
                        let room_id = *room_id;
                        drop(state);
                        let _ = self.event_bus.send(SystemEvent::Ui(UiAction::LeaveRoom { room_id }));
                    }
                }
                crate::core::commands::Command::Dm { user, message: _ } => {
                    // Find peer by username
                    let state = self.state.read().await;
                    let peer = state.peers.values().find(|p| p.username == user || p.display_name == user);
                    if let Some(peer) = peer {
                        let peer_id = peer.peer_id;
                        drop(state);
                        let _ = self.event_bus.send(SystemEvent::Ui(UiAction::StartDm { peer_id }));
                        // Send the message after creating DM
                        // TODO: Need to wait for DM to be created first
                    } else {
                        let mut state = self.state.write().await;
                        state.add_notification(format!("User not found: {}", user));
                    }
                }
                crate::core::commands::Command::DmView(user) => {
                    let state = self.state.read().await;
                    let peer = state.peers.values().find(|p| p.username == user || p.display_name == user);
                    if let Some(peer) = peer {
                        let peer_id = peer.peer_id;
                        drop(state);
                        let _ = self.event_bus.send(SystemEvent::Ui(UiAction::StartDm { peer_id }));
                    } else {
                        let mut state = self.state.write().await;
                        state.add_notification(format!("User not found: {}", user));
                    }
                }
                crate::core::commands::Command::Help => {
                    let mut state = self.state.write().await;
                    state.add_notification("Commands:".to_string());
                    state.add_notification("  /help /settings /about".to_string());
                    state.add_notification("  /join <code> /create <name> /leave /invite <user>".to_string());
                    state.add_notification("  /dm <user> /nick <name> /color <hex> /status <text>".to_string());
                    state.add_notification("  /users /rooms /search <query> /rename <name>".to_string());
                    state.add_notification("  /deleteroom /deletedm /clear /compact".to_string());
                    state.add_notification("  /toggle-offline /favorite /unfavorite".to_string());
                }
                crate::core::commands::Command::Color(color) => {
                    let _ = self.event_bus.send(SystemEvent::Ui(UiAction::ChangeColor { color }));
                }
                crate::core::commands::Command::Theme(theme) => {
                    let mut state = self.state.write().await;
                    state.add_notification(format!("Theme changed to: {}", theme));
                }
                crate::core::commands::Command::Status(status) => {
                    let _ = self.event_bus.send(SystemEvent::Ui(UiAction::SetStatus { status }));
                }
                crate::core::commands::Command::Users => {
                    let state = self.state.read().await;
                    let count = state.peers.len();
                    let online = state.peers.values().filter(|p| p.presence == crate::users::PresenceState::Online).count();
                    let mut state = self.state.write().await;
                    state.add_notification(format!("{} peers ({} online)", count, online));
                }
                crate::core::commands::Command::Rooms => {
                    match self.database.get_all_rooms() {
                        Ok(rooms) => {
                            let mut state = self.state.write().await;
                            state.add_notification(format!("{} rooms available", rooms.len()));
                            for (_id, name, _, _, invite, _) in &rooms {
                                state.add_notification(format!("  {} [{}]", name, invite));
                            }
                        }
                        Err(e) => {
                            tracing::error!("Failed to list rooms: {}", e);
                        }
                    }
                }
                crate::core::commands::Command::Whois(username) => {
                    let state = self.state.read().await;
                    let peer = state.peers.values().find(|p| p.username == username || p.display_name == username);
                    if let Some(peer) = peer {
                        let mut state = self.state.write().await;
                        state.add_notification(format!("{} ({}) - {} - {:?}",
                            peer.display_name, peer.username, peer.peer_id, peer.presence));
                    } else {
                        let mut state = self.state.write().await;
                        state.add_notification(format!("User not found: {}", username));
                    }
                }
                crate::core::commands::Command::Search(query) => {
                    let _ = self.event_bus.send(SystemEvent::Ui(UiAction::SearchMessages { query }));
                }
                crate::core::commands::Command::Invite(username) => {
                    let state = self.state.read().await;
                    if let Some(crate::core::state::ActiveView::Room(room_id)) = &state.active_view {
                        let _room_id = *room_id;
                        drop(state);
                        // TODO: Send invite to user
                        let mut state = self.state.write().await;
                        state.add_notification(format!("Invite sent to {}", username));
                    }
                }
                crate::core::commands::Command::About => {
                    let mut state = self.state.write().await;
                    state.add_notification(format!("LanChat v{} - Decentralized LAN Chat", crate::core::APP_VERSION));
                    state.add_notification("Every instance is a peer, client, and server.".to_string());
                }
                crate::core::commands::Command::Compact => {
                    let _ = self.event_bus.send(SystemEvent::Ui(UiAction::ToggleCompact));
                }
                crate::core::commands::Command::ToggleOffline => {
                    let _ = self.event_bus.send(SystemEvent::Ui(UiAction::ToggleOfflineUsers));
                }
                crate::core::commands::Command::Favorite => {
                    let state = self.state.read().await;
                    if let Some(crate::core::state::ActiveView::Room(room_id)) = &state.active_view {
                        let room_id = *room_id;
                        drop(state);
                        let _ = self.event_bus.send(SystemEvent::Ui(UiAction::AddFavorite { room_id }));
                    }
                }
                crate::core::commands::Command::Unfavorite => {
                    let state = self.state.read().await;
                    if let Some(crate::core::state::ActiveView::Room(room_id)) = &state.active_view {
                        let room_id = *room_id;
                        drop(state);
                        let _ = self.event_bus.send(SystemEvent::Ui(UiAction::RemoveFavorite { room_id }));
                    }
                }
                crate::core::commands::Command::Export => {
                    let mut state = self.state.write().await;
                    state.add_notification("Export not yet implemented".to_string());
                }
                crate::core::commands::Command::Import => {
                    let mut state = self.state.write().await;
                    state.add_notification("Import not yet implemented".to_string());
                }
                crate::core::commands::Command::Reconnect => {
                    let mut state = self.state.write().await;
                    state.add_notification("Reconnecting...".to_string());
                }
                crate::core::commands::Command::Clear => {
                    // UI handles this
                }
                crate::core::commands::Command::Settings => {
                    tracing::info!("Settings command received, opening settings popup");
                    let state = self.state.read().await;
                    tracing::info!("Current onboarding state: {:?}", state.onboarding.is_some());
                    tracing::info!("Current settings state: {:?}", state.settings.is_some());
                    let username = state.user.username.clone();
                    let display_name = state.user.display_name.clone();
                    let color = state.user.color.clone();
                    let status = state.user.status.clone().unwrap_or_default();
                    let color_preset = crate::core::state::COLOR_PRESETS
                        .iter().position(|(h, _)| *h == color).unwrap_or(0);
                    drop(state);
                    let mut state = self.state.write().await;
                    tracing::info!("Setting settings state to Some");
                    state.settings = Some(crate::core::state::SettingsState {
                        selected_field: 0,
                        editing: false,
                        username,
                        display_name,
                        color,
                        color_preset_index: color_preset,
                        status,
                        input_buffer: String::new(),
                    });
                }
                crate::core::commands::Command::Rename(new_name) => {
                    let state = self.state.read().await;
                    if let Some(crate::core::state::ActiveView::Room(room_id)) = &state.active_view {
                        let room_id = *room_id;
                        drop(state);
                        let _ = self.database.rename_room(&room_id, &new_name);
                        let mut state = self.state.write().await;
                        if let Some(room) = state.rooms.get_mut(&room_id) {
                            room.name = new_name.clone();
                        }
                        state.add_notification(format!("Room renamed to: {}", new_name));
                    } else {
                        let mut state = self.state.write().await;
                        state.add_notification("Not in a room".to_string());
                    }
                }
                crate::core::commands::Command::DeleteRoom => {
                    let state = self.state.read().await;
                    if let Some(crate::core::state::ActiveView::Room(room_id)) = &state.active_view {
                        let room_id = *room_id;
                        drop(state);
                        let _ = self.database.delete_room(&room_id);
                        let mut state = self.state.write().await;
                        state.rooms.remove(&room_id);
                        state.message_cache.remove(&room_id.0.to_string());
                        state.active_view = None;
                        state.add_notification("Room deleted".to_string());
                    } else {
                        let mut state = self.state.write().await;
                        state.add_notification("Not in a room".to_string());
                    }
                }
                crate::core::commands::Command::DeleteDm => {
                    let state = self.state.read().await;
                    if let Some(crate::core::state::ActiveView::Dm(dm_id)) = &state.active_view {
                        let dm_id = *dm_id;
                        drop(state);
                        let _ = self.database.delete_dm_conversation(&dm_id);
                        let mut state = self.state.write().await;
                        state.dms.remove(&dm_id);
                        state.message_cache.remove(&dm_id.0.to_string());
                        state.active_view = None;
                        state.add_notification("DM conversation deleted".to_string());
                    } else {
                        let mut state = self.state.write().await;
                        state.add_notification("Not in a DM".to_string());
                    }
                }
                _ => {
                    let mut state = self.state.write().await;
                    state.add_notification(format!("Unknown command: {}", input));
                }
            },
            Ok(None) => {
                // Regular message, not a command
            }
            Err(e) => {
                let mut state = self.state.write().await;
                state.add_notification(format!("Error: {}", e));
            }
        }
    }
}

fn generate_invite_code() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let letters: Vec<char> = "ABCDEFGHJKLMNPQRSTUVWXYZ".chars().collect();
    let alphanum: Vec<char> = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789".chars().collect();

    let prefix: String = (0..4)
        .map(|_| letters[rng.gen_range(0..letters.len())])
        .collect();
    let suffix: String = (0..4)
        .map(|_| alphanum[rng.gen_range(0..alphanum.len())])
        .collect();

    format!("{}-{}", prefix, suffix)
}
