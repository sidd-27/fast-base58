#[repr(align(64))]
pub struct Alphabet {
    /// ASCII to Value (0..57). 0xFF denotes invalid characters.
    pub decode: [u8; 256],
    /// Value (0..57) to ASCII.
    pub encode: [u8; 58],
}

pub const BITCOIN: Alphabet = {
    let mut decode = [0xffu8; 256];
    let encode = *b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    
    let mut i = 0;
    while i < 58 {
        decode[encode[i] as usize] = i as u8;
        i += 1;
    }
    
    Alphabet { encode, decode }
};
