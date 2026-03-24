#[cfg(test)]
mod tests {
    use crate::identity::Identity;
    use crate::fields::{encrypt_field, decrypt_field, generate_sdk};
    use crate::team::{seal_sdk, open_sdk};

    #[test]
    fn test_e2ee_sharing_flow() {
        // 1. Setup Users
        let alice = Identity::generate();
        let bob = Identity::generate();

        // 2. Alice has a secret (e.g. SSH Password)
        let password = b"super-secret-password";
        let sdk = generate_sdk();
        let encrypted_password = encrypt_field(password, &sdk);

        // 3. Alice shares the SDK with Bob
        let sealed_sdk = seal_sdk(&sdk, &bob.public);

        // 4. Bob receives the sealed SDK and opens it
        let opened_sdk = open_sdk(&sealed_sdk, &bob).expect("Bob should be able to open SDK");

        assert_eq!(sdk, opened_sdk);

        // 5. Bob decrypts the host password
        let decrypted_password = decrypt_field(&encrypted_password, &opened_sdk)
            .expect("Bob should be able to decrypt the field");

        assert_eq!(password, decrypted_password.as_slice());
    }
}
