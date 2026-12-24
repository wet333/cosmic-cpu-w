//! La suma de control de los SPD (CRC-16/XMODEM).

/// Todos los bloques protegidos terminan igual: los datos y después su suma, en 2 bytes.
pub(crate) fn is_valid(block: &[u8]) -> bool {
    match block.split_last_chunk::<2>() {
        Some((data, stored)) => checksum(data) == u16::from_le_bytes(*stored),
        None => false,
    }
}

pub(crate) fn checksum(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for byte in data {
        crc ^= u16::from(*byte) << 8;
        for _ in 0..8 {
            let overflows = crc & 0x8000 != 0;
            crc <<= 1;
            if overflows {
                crc ^= 0x1021;
            }
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_published_check_value() {
        assert_eq!(checksum(b"123456789"), 0x31C3);
    }

    #[test]
    fn one_wrong_bit_is_noticed() {
        let mut block = b"123456789\xC3\x31".to_vec();
        assert!(is_valid(&block));
        block[3] ^= 1;
        assert!(!is_valid(&block));
    }

    #[test]
    fn a_block_without_room_for_the_checksum_is_not_valid() {
        assert!(!is_valid(&[0]));
    }
}
