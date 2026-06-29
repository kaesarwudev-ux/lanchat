use super::tcp::{connect_to_peer, TcpServer};
use super::udp::UdpDiscovery;
use super::NetworkError;
use crate::core::protocol::{DiscoveryPayload, Packet, Payload};
use crate::core::state::AppState;
use crate::core::PeerId;
use ed25519_dalek::SigningKey;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tokio::time::{interval, Duration};

pub struct NetworkManager {
    app_state: AppState,
    signing_key: SigningKey,
    active_connections: Arc<RwLock<HashMap<PeerId, mpsc::Sender<Packet>>>>,
}

impl NetworkManager {
    pub fn new(app_state: AppState, signing_key: SigningKey) -> Self {
        Self {
            app_state,
            signing_key,
            active_connections: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn run(
        self,
        incoming_packet_tx: mpsc::Sender<Packet>,
        mut outgoing_rx: mpsc::Receiver<Packet>,
    ) -> Result<(), NetworkError> {
        let (tcp_conn_tx, mut tcp_conn_rx) = mpsc::channel(32);

        // Start TCP Server
        let tcp_server = TcpServer::bind(0).await?;
        let local_tcp_port = tcp_server.local_port()?;
        tracing::info!("TCP server on port {}", local_tcp_port);

        tokio::spawn(async move {
            tcp_server.run(tcp_conn_tx).await;
        });

        // Start UDP Discovery
        let udp_discovery = Arc::new(UdpDiscovery::new()?);

        // Discovery Broadcaster (every 3 seconds)
        let udp_bc = udp_discovery.clone();
        let state_bc = self.app_state.clone();
        let key_bc = self.signing_key.clone();
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(3));
            loop {
                ticker.tick().await;
                let state = state_bc.read().await;
                let payload = Payload::Discovery(DiscoveryPayload {
                    username: state.user.username.clone(),
                    display_name: state.user.display_name.clone(),
                    app_version: crate::core::APP_VERSION.to_string(),
                    public_key: key_bc.verifying_key().to_bytes().to_vec(),
                    port: local_tcp_port,
                });
                if let Ok(packet) = Packet::new_signed(state.identity.peer_id, payload, &key_bc) {
                    drop(state);
                    let _ = udp_bc.broadcast(&packet).await;
                }
            }
        });

        // Discovery Receiver + auto-connect to new peers
        let udp_rx = udp_discovery.clone();
        let packet_tx_rx = incoming_packet_tx.clone();
        let state_rx = self.app_state.clone();
        let key_rx = self.signing_key.clone();
        let conns_rx = self.active_connections.clone();

        tokio::spawn(async move {
            loop {
                match udp_rx.recv_packet().await {
                    Ok((packet, addr)) => {
                        if let Payload::Discovery(ref disc) = packet.payload {
                            let self_id = state_rx.read().await.identity.peer_id;
                            if packet.sender == self_id {
                                continue; // Skip own broadcasts
                            }

                            // Auto-connect to discovered peer if not already connected
                            let already_connected = conns_rx.read().await.contains_key(&packet.sender);
                            if !already_connected {
                                let peer_ip = addr.ip().to_string();
                                let peer_port = disc.port;
                                let sender = packet.sender;
                                let tx_clone = packet_tx_rx.clone();
                                let conns_for_spawn = conns_rx.clone();
                                let state_clone = state_rx.clone();
                                let key_clone = key_rx.clone();

                                tokio::spawn(async move {
                                    match connect_to_peer(&peer_ip, peer_port).await {
                                        Ok(mut conn) => {
                                            tracing::info!("Connected to peer {} at {}:{}", sender, peer_ip, peer_port);

                                            // Send hello packet
                                            let state = state_clone.read().await;
                                            let hello_payload = Payload::Discovery(DiscoveryPayload {
                                                username: state.user.username.clone(),
                                                display_name: state.user.display_name.clone(),
                                                app_version: crate::core::APP_VERSION.to_string(),
                                                public_key: key_clone.verifying_key().to_bytes().to_vec(),
                                                port: 0,
                                            });
                                            drop(state);

                                            if let Ok(hello) = Packet::new_signed(
                                                state_clone.read().await.identity.peer_id,
                                                hello_payload,
                                                &key_clone,
                                            ) {
                                                let _ = conn.send_packet(hello).await;
                                            }

                                            // Create channel for sending to this peer
                                            let (peer_tx, _peer_rx) = mpsc::channel::<Packet>(64);
                                            conns_for_spawn.write().await.insert(sender, peer_tx);

                                            // Forward received packets from this peer
                                            let tx = tx_clone.clone();
                                            let conns_disconnect = conns_for_spawn.clone();
                                            tokio::spawn(async move {
                                                while let Ok(Some(packet)) = conn.receive_packet().await {
                                                    if tx.send(packet).await.is_err() {
                                                        break;
                                                    }
                                                }
                                                conns_disconnect.write().await.remove(&sender);
                                                tracing::info!("Peer {} disconnected", sender);
                                            });
                                        }
                                        Err(e) => {
                                            tracing::debug!("Could not connect to peer {}: {}", sender, e);
                                        }
                                    }
                                });
                            }

                            // Forward discovery packet to app
                            let _ = packet_tx_rx.send(packet).await;
                        }
                    }
                    Err(e) => tracing::warn!("UDP recv error: {}", e),
                }
            }
        });

        // Handle incoming TCP connections (from other peers connecting to us)
        let packet_tx_tcp = incoming_packet_tx.clone();
        let conns_tcp = self.active_connections.clone();
        tokio::spawn(async move {
            while let Some(mut conn) = tcp_conn_rx.recv().await {
                let tx = packet_tx_tcp.clone();
                let conns = conns_tcp.clone();
                tokio::spawn(async move {
                    // Read first packet to identify the peer
                    if let Ok(Some(first_packet)) = conn.receive_packet().await {
                        let peer_id = first_packet.sender;

                        // Create channel for sending to this peer
                        let (peer_tx, _) = mpsc::channel::<Packet>(64);
                        conns.write().await.insert(peer_id, peer_tx);

                        // Forward first packet
                        let _ = tx.send(first_packet).await;

                        // Continue reading packets
                        while let Ok(Some(packet)) = conn.receive_packet().await {
                            if tx.send(packet).await.is_err() {
                                break;
                            }
                        }
                        conns.write().await.remove(&peer_id);
                    }
                });
            }
        });

        // Handle outgoing packets from the app (broadcast to all connected peers)
        let conns_out = self.active_connections.clone();
        tokio::spawn(async move {
            while let Some(packet) = outgoing_rx.recv().await {
                let conns = conns_out.read().await;
                for (peer_id, tx) in conns.iter() {
                    if *peer_id != packet.sender {
                        let _ = tx.send(packet.clone()).await;
                    }
                }
            }
        });

        Ok(())
    }

    /// Send a packet to all connected peers
    pub async fn broadcast_to_peers(&self, packet: Packet) {
        let conns = self.active_connections.read().await;
        for (peer_id, tx) in conns.iter() {
            if *peer_id != packet.sender {
                let _ = tx.send(packet.clone()).await;
            }
        }
    }

    /// Get connected peer IDs
    pub async fn connected_peers(&self) -> Vec<PeerId> {
        self.active_connections.read().await.keys().copied().collect()
    }
}
