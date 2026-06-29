use super::NetworkError;
use crate::core::protocol::Packet;
use bytes::BytesMut;
use tokio_util::codec::{Decoder, Encoder, LengthDelimitedCodec};

pub struct PacketCodec {
    inner: LengthDelimitedCodec,
}

impl Default for PacketCodec {
    fn default() -> Self {
        Self::new()
    }
}

impl PacketCodec {
    pub fn new() -> Self {
        Self {
            // max frame length 8MB
            inner: LengthDelimitedCodec::builder()
                .max_frame_length(8 * 1024 * 1024)
                .new_codec(),
        }
    }
}

impl Decoder for PacketCodec {
    type Item = Packet;
    type Error = NetworkError;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        match self.inner.decode(src)? {
            Some(bytes) => {
                let packet: Packet = serde_json::from_slice(&bytes)?;
                Ok(Some(packet))
            }
            None => Ok(None),
        }
    }
}

impl Encoder<Packet> for PacketCodec {
    type Error = NetworkError;

    fn encode(&mut self, item: Packet, dst: &mut BytesMut) -> Result<(), Self::Error> {
        let bytes = serde_json::to_vec(&item)?;
        self.inner.encode(bytes.into(), dst)?;
        Ok(())
    }
}
