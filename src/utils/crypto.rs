use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use chacha20poly1305::ChaCha20Poly1305;
use rand::Rng;

#[derive(Clone)]
pub struct CryptoEngine {
    key: [u8; 32],
}

pub struct EncryptedBlob {
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub encrypted_key: Vec<u8>,
    pub key_nonce: Vec<u8>,
}

impl CryptoEngine {
    pub fn new(master_key: &[u8; 32]) -> Self {
        CryptoEngine { key: *master_key }
    }

    pub fn encrypt_file(&self, plaintext: &[u8]) -> Option<EncryptedBlob> {
        let mut rng = rand::thread_rng();
        let mut file_key = [0u8; 32];
        rng.fill(&mut file_key);
        let mut n1 = [0u8; 12];
        rng.fill(&mut n1);

        let cipher =
            ChaCha20Poly1305::new(chacha20poly1305::Key::from_slice(&file_key));
        let ct = cipher
            .encrypt(chacha20poly1305::Nonce::from_slice(&n1), plaintext)
            .ok()?;

        let mut n2 = [0u8; 12];
        rng.fill(&mut n2);
        let master = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&self.key));
        let ek = master
            .encrypt(Nonce::from_slice(&n2), file_key.as_ref())
            .ok()?;

        Some(EncryptedBlob {
            ciphertext: ct,
            nonce: n1.to_vec(),
            encrypted_key: ek,
            key_nonce: n2.to_vec(),
        })
    }

    pub fn seal(&self, data: &[u8]) -> Vec<u8> {
        let mut rng = rand::thread_rng();
        let mut n = [0u8; 12];
        rng.fill(&mut n);
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&self.key));
        let ct = cipher
            .encrypt(Nonce::from_slice(&n), data)
            .unwrap_or_default();
        let mut out = n.to_vec();
        out.extend(ct);
        out
    }

    pub fn unseal(&self, data: &[u8]) -> Option<Vec<u8>> {
        if data.len() < 12 {
            return None;
        }
        let (n, ct) = data.split_at(12);
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&self.key));
        cipher.decrypt(Nonce::from_slice(n), ct).ok()
    }
}
