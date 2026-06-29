use crate::core::protocol::Packet;
use crate::core::{DmId, MessageId, PeerId, RoomId};
use crate::storage::Message;
use crate::users::PeerInfo;
use tokio::sync::broadcast;

/// Core events that drive the application
#[derive(Debug, Clone)]
pub enum SystemEvent {
    /// Network-related events
    Network(NetworkEvent),
    /// User Interface actions
    Ui(UiAction),
    /// Application state changes
    StateChanged(StateChangeEvent),
    /// Request to shutdown the application
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum NetworkEvent {
    /// An incoming packet was received from a peer
    PacketReceived(Packet),
    /// A new peer was discovered on the network
    PeerDiscovered(PeerInfo),
    /// We successfully connected to a peer via TCP
    PeerConnected(PeerId),
    /// A TCP connection to a peer was lost
    PeerDisconnected(PeerId),
    /// A peer's presence changed
    PeerPresenceChanged {
        peer_id: PeerId,
        presence: crate::users::PresenceState,
    },
}

#[derive(Debug, Clone)]
pub enum UiAction {
    /// User wants to send a message to a room
    SendMessage { room_id: RoomId, content: String },
    /// User wants to send a direct message
    SendDirectMessage { dm_id: DmId, content: String },
    /// User selected a different view
    NavigateTo(crate::core::state::ActiveView),
    /// User executed a slash command
    ExecuteCommand { command: String },
    /// User wants to create a room
    CreateRoom { name: String, description: String, is_public: bool },
    /// User wants to join a room
    JoinRoom { invite_code: String },
    /// User wants to leave a room
    LeaveRoom { room_id: RoomId },
    /// User wants to invite someone to a room
    InviteUser { room_id: RoomId, username: String },
    /// User wants to start a DM conversation
    StartDm { peer_id: PeerId },
    /// User wants to edit a message
    EditMessage { message_id: MessageId, new_content: String },
    /// User wants to delete a message
    DeleteMessage { message_id: MessageId },
    /// User wants to pin a message
    PinMessage { message_id: MessageId, channel_id: String },
    /// User wants to unpin a message
    UnpinMessage { message_id: MessageId, channel_id: String },
    /// User wants to add a reaction
    AddReaction { message_id: MessageId, emoji: String },
    /// User wants to remove a reaction
    RemoveReaction { message_id: MessageId, emoji: String },
    /// User wants to search messages
    SearchMessages { query: String },
    /// User wants to change their display name
    ChangeNick { new_name: String },
    /// User wants to change their profile color
    ChangeColor { color: String },
    /// User wants to change theme
    ChangeTheme { theme: String },
    /// User wants to set their status
    SetStatus { status: String },
    /// User wants to see who is in the current channel
    ListUsers,
    /// User wants to see all rooms
    ListRooms,
    /// User wants to see who a user is
    WhoIs { username: String },
    /// User wants to load messages for a channel
    LoadMessages { channel_id: String },
    /// User wants to toggle compact mode
    ToggleCompact,
    /// User wants to toggle offline users visibility
    ToggleOfflineUsers,
    /// User wants to add a room to favorites
    AddFavorite { room_id: RoomId },
    /// User wants to remove a room from favorites
    RemoveFavorite { room_id: RoomId },
    /// User wants to export chat history
    ExportChat { channel_id: String },
    /// User wants to import chat history
    ImportChat { data: String },
    /// User wants to reconnect to peers
    Reconnect,
    /// User wants to clear the screen
    ClearScreen,
    /// User wants to set room topic
    SetTopic { room_id: RoomId, topic: String },
    /// User wants to set room description
    SetDescription { room_id: RoomId, description: String },
}

#[derive(Debug, Clone)]
pub enum StateChangeEvent {
    /// A new message was added to the state
    NewMessage(Message),
    /// A message was edited
    MessageEdited {
        message_id: MessageId,
        new_content: String,
    },
    /// A message was deleted (soft)
    MessageDeleted { message_id: MessageId },
    /// Peer presence was updated
    PeerUpdated(PeerInfo),
    /// A new room was created
    RoomCreated { room_id: RoomId, name: String },
    /// A room was joined
    RoomJoined { room_id: RoomId },
    /// A room was left
    RoomLeft { room_id: RoomId },
    /// A new DM conversation was created
    DmCreated { dm_id: DmId, peer_id: PeerId },
    /// Reactions were updated
    ReactionUpdated {
        message_id: MessageId,
        emoji: String,
        count: usize,
    },
    /// A message was pinned
    MessagePinned { message_id: MessageId, channel_id: String },
    /// A message was unpinned
    MessageUnpinned { message_id: MessageId, channel_id: String },
    /// Typing indicator received
    TypingIndicator {
        peer_id: PeerId,
        channel_id: String,
        is_typing: bool,
    },
    /// User profile was updated
    ProfileUpdated { user_id: PeerId },
    /// Settings were changed
    SettingsChanged,
    /// Messages loaded for a channel
    MessagesLoaded {
        channel_id: String,
        messages: Vec<Message>,
    },
}

/// The central event bus for the application
#[derive(Clone)]
pub struct EventBus {
    sender: broadcast::Sender<SystemEvent>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<SystemEvent> {
        self.sender.subscribe()
    }

    pub fn send(
        &self,
        event: SystemEvent,
    ) -> Result<usize, Box<broadcast::error::SendError<SystemEvent>>> {
        self.sender.send(event).map_err(Box::new)
    }
}
