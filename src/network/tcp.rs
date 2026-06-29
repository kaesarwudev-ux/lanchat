use super::codec::PacketCodec;
use super::NetworkError;
use crate::core::protocol::Packet;
use futures::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio_util::codec::Framed;

pub struct TcpConnection {
    framed: Framed<TcpStream, PacketCodec>,
}

impl TcpConnection {
    pub fn new(stream: TcpStream) -> Self {
        Self {
            framed: Framed::new(stream, PacketCodec::new()),
        }
    }

    pub async fn send_packet(&mut self, packet: Packet) -> Result<(), NetworkError> {
        self.framed.send(packet).await
    }

    pub async fn receive_packet(&mut self) -> Result<Option<Packet>, NetworkError> {
        self.framed.next().await.transpose()
    }
}

pub struct TcpServer {
    listener: TcpListener,
}

impl TcpServer {
    pub async fn bind(port: u16) -> std::io::Result<Self> {
        let listener = TcpListener::bind(("0.0.0.0", port)).await?;
        Ok(Self { listener })
    }

    pub fn local_port(&self) -> std::io::Result<u16> {
        self.listener.local_addr().map(|addr| addr.port())
    }

    /// Accept incoming connections in a loop and send them to the provided channel
    pub async fn run(self, tx: mpsc::Sender<TcpConnection>) {
        loop {
            match self.listener.accept().await {
                Ok((stream, addr)) => {
                    tracing::debug!("Accepted TCP connection from {}", addr);
                    let conn = TcpConnection::new(stream);
                    if tx.send(conn).await.is_err() {
                        tracing::warn!("TCP connection receiver dropped, shutting down server");
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!("Error accepting TCP connection: {}", e);
                }
            }
        }
    }
}

pub async fn connect_to_peer(ip: &str, port: u16) -> std::io::Result<TcpConnection> {
    let stream = TcpStream::connect((ip, port)).await?;
    Ok(TcpConnection::new(stream))
}
