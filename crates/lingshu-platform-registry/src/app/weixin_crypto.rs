use aes::cipher::block_padding::Pkcs7;
use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyInit};

type Aes128EcbEnc = ecb::Encryptor<aes::Aes128>;
type Aes128EcbDec = ecb::Decryptor<aes::Aes128>;

pub fn aes128_ecb_encrypt(key: &[u8; 16], plaintext: &[u8]) -> Vec<u8> {
    Aes128EcbEnc::new(key.into()).encrypt_padded_vec_mut::<Pkcs7>(plaintext)
}

pub fn aes128_ecb_decrypt(key: &[u8; 16], ciphertext: &[u8]) -> Result<Vec<u8>, &'static str> {
    Aes128EcbDec::new(key.into())
        .decrypt_padded_vec_mut::<Pkcs7>(ciphertext)
        .map_err(|_| "AES-128-ECB decryption failed")
}

pub fn parse_aes128_key(input: &[u8]) -> Result<[u8; 16], &'static str> {
    if input.len() == 16 {
        let mut key = [0u8; 16];
        key.copy_from_slice(input);
        Ok(key)
    } else if input.len() == 32 {
        let hex_str = std::str::from_utf8(input).map_err(|_| "invalid hex key")?;
        let bytes = hex_decode(hex_str)?;
        if bytes.len() != 16 {
            return Err("hex key does not decode to 16 bytes");
        }
        let mut key = [0u8; 16];
        key.copy_from_slice(&bytes);
        Ok(key)
    } else {
        Err("AES key must be 16 bytes or 32 hex chars")
    }
}

fn hex_decode(s: &str) -> Result<Vec<u8>, &'static str> {
    if !s.len().is_multiple_of(2) {
        return Err("odd-length hex string");
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| "invalid hex char"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes128_ecb_roundtrip() {
        let key = [0x42u8; 16];
        let plaintext = b"Hello, WeChat CDN!";
        let ct = aes128_ecb_encrypt(&key, plaintext);
        let pt = aes128_ecb_decrypt(&key, &ct).unwrap();
        assert_eq!(pt, plaintext);
    }

    #[test]
    fn parse_key_raw_16() {
        let raw = [0x42u8; 16];
        let key = parse_aes128_key(&raw).unwrap();
        assert_eq!(key, raw);
    }

    #[test]
    fn parse_key_hex_32() {
        let hex16 = b"42424242424242424242424242424242";
        let key = parse_aes128_key(hex16).unwrap();
        assert_eq!(key, [0x42u8; 16]);
    }
}