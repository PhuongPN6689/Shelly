use x25519_dalek::{StaticSecret, PublicKey};
use rand::rngs::OsRng;
use base64::{engine::general_purpose, Engine as _};

pub struct Identity {
    pub secret: StaticSecret,
    pub public: PublicKey,
}

impl Identity {
    pub fn generate() -> Self {
        let secret = StaticSecret::random_from_rng(OsRng);
        let public = PublicKey::from(&secret);
        Self { secret, public }
    }

    pub fn to_base64_public(&self) -> String {
        general_purpose::STANDARD.encode(self.public.as_bytes())
    }

    pub fn from_bytes(secret_bytes: [u8; 32]) -> Self {
        let secret = StaticSecret::from(secret_bytes);
        let public = PublicKey::from(&secret);
        Self { secret, public }
    }
}
