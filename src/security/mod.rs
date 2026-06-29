pub mod trust;
pub mod encryption;

use crate::users::Identity;
use ed25519_dalek::{SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct LocalIdentity {
    pub identity: Identity,
    pub signing_key: SigningKey,
}

impl LocalIdentity {
    pub fn load_or_create() -> Result<Self, anyhow::Error> {
        let path = Self::key_path()?;

        if path.exists() {
            let data = fs::read_to_string(&path)?;
            let key_data: KeyData = serde_json::from_str(&data)?;
            let key_bytes: [u8; 32] = key_data.secret_key
                .try_into()
                .map_err(|_| anyhow::anyhow!("Invalid key length"))?;
            let signing_key = SigningKey::from_bytes(&key_bytes);
            let peer_id = crate::core::PeerId(key_data.peer_id);

            Ok(Self {
                identity: Identity { peer_id },
                signing_key,
            })
        } else {
            let signing_key = SigningKey::generate(&mut rand::thread_rng());
            let peer_id = crate::core::PeerId(uuid::Uuid::new_v4());

            let key_data = KeyData {
                peer_id: peer_id.0,
                secret_key: signing_key.to_bytes().to_vec(),
            };

            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, serde_json::to_string_pretty(&key_data)?)?;

            Ok(Self {
                identity: Identity { peer_id },
                signing_key,
            })
        }
    }

    fn key_path() -> Result<PathBuf, anyhow::Error> {
        let data_dir = dirs::data_local_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine data directory"))?
            .join("lanchat");
        Ok(data_dir.join("identity.json"))
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing_key.verifying_key()
    }
}

#[derive(Serialize, Deserialize)]
struct KeyData {
    peer_id: uuid::Uuid,
    secret_key: Vec<u8>,
}
