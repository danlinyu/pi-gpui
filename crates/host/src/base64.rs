//! Base64 for file contents inside JSON; a crate for two functions would be
//! most of the program's dependencies.

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let value = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for index in 0..4 {
            if index <= chunk.len() {
                let position = (value >> (18 - 6 * index)) & 63;
                text.push(char::from(ALPHABET[position as usize]));
            } else {
                text.push('=');
            }
        }
    }
    text
}

pub fn decode(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let chunks = text.len() / 4;
    for (number, chunk) in text.chunks(4).enumerate() {
        let padding = chunk.iter().rev().take_while(|byte| **byte == b'=').count();
        if padding > 2 || (padding > 0 && number + 1 != chunks) {
            return None;
        }
        let mut value = 0u32;
        for byte in &chunk[..4 - padding] {
            let position = ALPHABET.iter().position(|known| known == byte)?;
            value = (value << 6) | position as u32;
        }
        value <<= 6 * padding;
        let all = [(value >> 16) as u8, (value >> 8) as u8, value as u8];
        bytes.extend_from_slice(&all[..3 - padding]);
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_length() {
        for length in 0..70 {
            let bytes: Vec<u8> = (0..length).map(|index| (index * 37 + 11) as u8).collect();
            assert_eq!(decode(&encode(&bytes)), Some(bytes));
        }
        assert_eq!(encode(b"pi"), "cGk=");
        assert_eq!(encode(b"p"), "cA==");
    }

    #[test]
    fn refuses_what_is_not_base64() {
        for text in ["a", "abc", "a=bc", "====", "ab==cd==", "a!cd"] {
            assert_eq!(decode(text), None, "{text}");
        }
    }
}
