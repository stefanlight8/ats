use std::num::ParseIntError;

#[inline]
pub fn convert_hex(data: &[u8]) -> Result<Vec<u8>, ParseIntError> {
    data.chunks(2)
        .map(|pair| {
            let hex = str::from_utf8(pair).unwrap();
            u8::from_str_radix(hex, 16)
        })
        .collect()
}