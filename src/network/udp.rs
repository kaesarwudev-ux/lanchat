use super::NetworkError;
use crate::core::protocol::Packet;
use socket2::{Domain, Protocol, Socket, Type};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use tokio::net::UdpSocket;

pub const DISCOVERY_PORT: u16 = 24890; // Just a specific port for LanChat
const BROADCAST_IP: Ipv4Addr = Ipv4Addr::new(255, 255, 255, 255);

pub struct UdpDiscovery {
    socket: UdpSocket,
}

impl UdpDiscovery {
    pub fn new() -> std::io::Result<Self> {
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;

        socket.set_reuse_address(true)?;
        #[cfg(not(windows))]
        socket.set_reuse_port(true)?;
        socket.set_broadcast(true)?;

        let addr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, DISCOVERY_PORT);
        socket.bind(&addr.into())?;

        // Use non-blocking mode for Tokio
        socket.set_nonblocking(true)?;

        let std_socket: std::net::UdpSocket = socket.into();
        let tokio_socket = UdpSocket::from_std(std_socket)?;

        Ok(Self {
            socket: tokio_socket,
        })
    }

    pub async fn broadcast(&self, packet: &Packet) -> Result<(), NetworkError> {
        let bytes = serde_json::to_vec(packet)?;
        let addr = SocketAddrV4::new(BROADCAST_IP, DISCOVERY_PORT);

        self.socket.send_to(&bytes, addr).await?;
        Ok(())
    }

    pub async fn recv_packet(&self) -> Result<(Packet, SocketAddr), NetworkError> {
        let mut buf = vec![0u8; 8192];
        let (len, addr) = self.socket.recv_from(&mut buf).await?;

        let packet: Packet = serde_json::from_slice(&buf[..len])?;
        Ok((packet, addr))
    }
}
