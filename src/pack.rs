use crate::Way;

/// Eight directions in six bytes. The first is in the lowest six bits.
pub fn pack(ways: [Way; 8]) -> [u8; 6] {
    let mut bits = 0u64;
    for way in ways.iter().rev() {
        bits = bits << 6 | u64::from(way.code());
    }
    let b = bits.to_le_bytes();
    [b[0], b[1], b[2], b[3], b[4], b[5]]
}

/// The eight directions in six bytes. Every six bytes are valid.
pub fn unpack(bytes: [u8; 6]) -> [Way; 8] {
    let bits = word(bytes);
    core::array::from_fn(|i| Way::from_code((bits >> (6 * i)) as u8))
}

/// All eight a quarter turn against the clock, in one go. Exact, and "no
/// direction" stays "no direction".
pub fn quarter_all(bytes: [u8; 6]) -> [u8; 6] {
    // In every six bits: add one to the upper two, without a carry to the next.
    const LOW: u64 = 0x4104_1041_0410;
    let bits = word(bytes);
    let b = (bits ^ LOW ^ ((bits & LOW) << 1)).to_le_bytes();
    [b[0], b[1], b[2], b[3], b[4], b[5]]
}

fn word(b: [u8; 6]) -> u64 {
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], 0, 0])
}
