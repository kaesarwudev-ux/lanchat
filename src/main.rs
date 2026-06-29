use lanchat::app::App;
use lanchat::config::AppConfig;
use lanchat::core::events::{EventBus, NetworkEvent, SystemEvent};
use lanchat::core::protocol::{Packet, Payload};
use lanchat::core::state::AppStateData;
use lanchat::database::Database;
use lanchat::network::manager::NetworkManager;
use lanchat::security::LocalIdentity;
use lanchat::ui::TerminalUi;
use lanchat::users::{PeerInfo, PresenceState, UserProfile};
use chrono::Utc;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tracing::info!("Starting LanChat v{}", lanchat::core::APP_VERSION);

    let config = AppConfig::load_or_create()?;
    let local_identity = LocalIdentity::load_or_create()?;
    let mut user_profile = UserProfile::load_or_create()?;
    user_profile.presence = PresenceState::Online;
    user_profile.save()?;

    let state_data = AppStateData::new(local_identity.identity.clone(), user_profile);
    let event_bus = EventBus::new(1024);
    let database = Database::new(Some(AppConfig::data_path("lanchat.db")?))?;

    // Insert self into peers table so FK constraints are satisfied
    {
        let self_peer = PeerInfo {
            peer_id: state_data.identity.peer_id,
            username: state_data.user.username.clone(),
            display_name: state_data.user.display_name.clone(),
            tcp_port: 0,
            app_version: lanchat::core::APP_VERSION.to_string(),
            last_seen: Utc::now().timestamp(),
            presence: PresenceState::Online,
        };
        let _ = database.insert_or_update_peer(&self_peer);
    }

    let mut state_data = state_data;

    // Check if this is first run (username starts with "user_")
    if state_data.user.username.starts_with("user_") {
        state_data.onboarding = Some(lanchat::core::state::OnboardingState::default());
    }

    if let Ok(rooms) = database.get_all_rooms() {
        for (id, name, desc, topic, _, _) in rooms {
            state_data.rooms.insert(id, lanchat::rooms::Room {
                room_id: id,
                name,
                description: Some(desc),
                topic: Some(topic),
                creator_id: Some(lanchat::core::UserId(state_data.identity.peer_id.0)),
            });
        }
    }

    if let Ok(dms) = database.get_all_dms() {
        for (dm_id, user_a, user_b) in dms {
            state_data.dms.insert(dm_id, lanchat::dms::DmConversation {
                dm_id,
                user_a: lanchat::core::UserId(user_a.0),
                user_b: lanchat::core::UserId(user_b.0),
            });
        }
    }

    let user_id_str = state_data.identity.peer_id.0.to_string();
    if let Ok(favorites) = database.get_favorites(&user_id_str) {
        state_data.favorites = favorites;
    }

    let (outgoing_tx, outgoing_rx) = mpsc::channel::<Packet>(256);

    let mut app = App::new(state_data, database, event_bus.clone(), local_identity.signing_key.clone());
    app.packet_tx = Some(outgoing_tx);
    let app_state = app.state.clone();

    tracing::info!("Application state initialized");

    let app_task = tokio::spawn({
        let app = app;
        async move {
            app.run().await;
        }
    });

    let self_peer_id = {
        let state = app_state.read().await;
        state.identity.peer_id
    };

    let (packet_tx, mut packet_rx) = mpsc::channel::<Packet>(256);

    let network_task = tokio::spawn({
        let app_state = app_state.clone();
        let signing_key = local_identity.signing_key.clone();
        async move {
            let manager = NetworkManager::new(app_state, signing_key);
            if let Err(error) = manager.run(packet_tx, outgoing_rx).await {
                tracing::error!("network manager failed to start: {}", error);
            }
        }
    });

    let bridge_task = tokio::spawn({
        let event_bus = event_bus.clone();
        async move {
            while let Some(packet) = packet_rx.recv().await {
                if packet.sender == self_peer_id {
                    continue;
                }

                let system_event = match &packet.payload {
                    Payload::Discovery(payload) => {
                        SystemEvent::Network(NetworkEvent::PeerDiscovered(PeerInfo {
                            peer_id: packet.sender,
                            username: payload.username.clone(),
                            display_name: payload.display_name.clone(),
                            tcp_port: payload.port,
                            app_version: payload.app_version.clone(),
                            last_seen: Utc::now().timestamp(),
                            presence: PresenceState::Online,
                        }))
                    }
                    _ => SystemEvent::Network(NetworkEvent::PacketReceived(packet)),
                };

                if let Err(error) = event_bus.send(system_event) {
                    tracing::debug!("event bridge stopping: {}", error);
                    break;
                }
            }
        }
    });

    let signal_task = tokio::spawn({
        let event_bus = event_bus.clone();
        async move {
            if tokio::signal::ctrl_c().await.is_ok() {
                let _ = event_bus.send(SystemEvent::Shutdown);
            }
        }
    });

    let mut ui = TerminalUi::new(app_state, event_bus.clone())?;
    tracing::info!(
        "Bootstrap complete. Launch with `cargo run` to open the terminal UI. Theme: {}",
        config.theme
    );
    let ui_result = ui.run().await;

    let _ = event_bus.send(SystemEvent::Shutdown);
    signal_task.abort();
    network_task.abort();
    bridge_task.abort();
    let _ = app_task.await;

    ui_result?;

    Ok(())
}
