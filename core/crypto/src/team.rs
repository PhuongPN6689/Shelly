use x25519_dalek::{StaticSecret, PublicKey};
use crate::fields::{encrypt_field, decrypt_field, EncryptedField};
use rand::rngs::OsRng;
use crate::identity::Identity;

pub fn seal_sdk(sdk: &[u8; 32], recipient_public_key: &PublicKey) -> EncryptedField {
    // Generate an ephemeral key pair for the sender
    let ephemeral_secret = StaticSecret::random_from_rng(OsRng);
    let ephemeral_public = PublicKey::from(&ephemeral_secret);

    // Compute shared secret
    let shared_secret = ephemeral_secret.diffie_hellman(recipient_public_key);
    
    // Encrypt the SDK using the shared secret
    let mut encrypted = encrypt_field(sdk, shared_secret.as_bytes());
    
    // Prepend ephemeral public key to the ciphertext so recipient can reconstruct shared secret
    let mut final_ciphertext = ephemeral_public.as_bytes().to_vec();
    final_ciphertext.extend(encrypted.ciphertext);
    encrypted.ciphertext = final_ciphertext;
    
    encrypted
}

pub fn open_sdk(encrypted_sdk: &EncryptedField, recipient_identity: &Identity) -> Result<[u8; 32], String> {
    if encrypted_sdk.ciphertext.len() < 32 {
        return Err("Invalid ciphertext length".to_string());
    }

    // Extract ephemeral public key
    let mut eph_pk_bytes = [0u8; 32];
    eph_pk_bytes.copy_from_slice(&encrypted_sdk.ciphertext[..32]);
    let ephemeral_public = PublicKey::from(eph_pk_bytes);

    // Compute shared secret
    let shared_secret = recipient_identity.secret.diffie_hellman(&ephemeral_public);

    // Decrypt the remaining ciphertext
    let mut field = encrypted_sdk.clone();
    field.ciphertext = encrypted_sdk.ciphertext[32..].to_vec();

    let decrypted = decrypt_field(&field, shared_secret.as_bytes())?;
    
    if decrypted.len() != 32 {
        return Err("Decrypted SDK size mismatch".to_string());
    }

    let mut sdk = [0u8; 32];
    sdk.copy_from_slice(&decrypted);
    Ok(sdk)
}
