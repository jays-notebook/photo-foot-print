/// Skip whole header segments because APP1 can contain a thumbnail with its own
/// scan. Keep the entire suffix so the comparison covers every scan and trailer.
pub fn scan(bytes: &[u8]) -> &[u8] {
    assert!(bytes.starts_with(&[0xff, 0xd8]));
    let mut offset = 2;
    while offset + 4 <= bytes.len() {
        assert_eq!(bytes[offset], 0xff, "invalid JPEG header marker");
        offset += match bytes[offset + 1] {
            0xff => 1,
            0x01 | 0xd0..=0xd7 => 2,
            0xda => {
                let scan = &bytes[offset..];
                assert!(scan.windows(2).any(|m| m == [0xff, 0xd9]), "missing EOI");
                return scan;
            }
            0xd9 => break,
            _ => {
                let length = u16::from_be_bytes([bytes[offset + 2], bytes[offset + 3]]) as usize;
                assert!(length >= 2 && offset + 2 + length <= bytes.len());
                2 + length
            }
        };
    }
    panic!("JPEG has no compressed scan");
}
