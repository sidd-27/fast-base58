pub mod alphabet;

use alphabet::{Alphabet, BITCOIN};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidCharacter { character: char, index: usize },
    OutputBufferTooSmall,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidCharacter { character, index } => {
                write!(f, "Invalid character '{}' at index {}", character, index)
            }
            Error::OutputBufferTooSmall => write!(f, "Output buffer too small"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Encodes the given bytes into a Base58 string using the Bitcoin alphabet.
pub fn encode(input: &[u8], output: &mut [u8]) -> Result<usize> {
    encode_with_alphabet(input, output, &BITCOIN)
}

/// Decodes the given Base58 string into bytes using the Bitcoin alphabet.
pub fn decode(input: &[u8], output: &mut [u8]) -> Result<usize> {
    decode_with_alphabet(input, output, &BITCOIN)
}

pub fn encode_with_alphabet(input: &[u8], output: &mut [u8], alphabet: &Alphabet) -> Result<usize> {
    if input.is_empty() {
        return Ok(0);
    }

    let mut zeroes = 0;
    while zeroes < input.len() && input[zeroes] == 0 {
        zeroes += 1;
    }

    if input.len() == 32 && zeroes == 0 {
        return encode_32_fast(input.try_into().unwrap(), output, alphabet);
    }

    let mut limbs = [0u32; 128];
    let mut num_limbs = 0;
    
    if input[zeroes..].is_empty() {
        if zeroes > output.len() {
            return Err(Error::OutputBufferTooSmall);
        }
        output[..zeroes].fill(alphabet.encode[0]);
        return Ok(zeroes);
    }

    // Convert input bytes to limbs (little-endian u32)
    for chunk in input[zeroes..].rchunks(4) {
        let mut val = 0u32;
        for &byte in chunk {
            val = (val << 8) | byte as u32;
        }
        limbs[num_limbs] = val;
        num_limbs += 1;
    }
    
    let mut out_idx = output.len();
    
    // Repeated division by 58
    loop {
        let mut rem = 0u64;
        let mut all_zero = true;
        
        let active_limbs = &mut limbs[..num_limbs];
        for limb in active_limbs.iter_mut().rev() {
            let val = (rem << 32) | (*limb as u64);
            let q = (val / 58) as u32;
            *limb = q;
            rem = val % 58;
            if q != 0 {
                all_zero = false;
            }
        }
        
        if out_idx == 0 {
            return Err(Error::OutputBufferTooSmall);
        }
        out_idx -= 1;
        output[out_idx] = alphabet.encode[rem as usize];
        
        if all_zero {
            break;
        }
        
        while num_limbs > 1 && limbs[num_limbs - 1] == 0 {
            num_limbs -= 1;
        }
    }

    // Add leading '1's
    for _ in 0..zeroes {
        if out_idx == 0 {
            return Err(Error::OutputBufferTooSmall);
        }
        out_idx -= 1;
        output[out_idx] = alphabet.encode[0];
    }

    let len = output.len() - out_idx;
    output.copy_within(out_idx.., 0);

    Ok(len)
}

#[inline(always)]
pub fn encode_32_fast(input: &[u8; 32], output: &mut [u8], alphabet: &Alphabet) -> Result<usize> {
    let zeroes = input.iter().take_while(|&&b| b == 0).count();

    let mut limbs = [
        u32::from_be_bytes(input[28..32].try_into().unwrap()),
        u32::from_be_bytes(input[24..28].try_into().unwrap()),
        u32::from_be_bytes(input[20..24].try_into().unwrap()),
        u32::from_be_bytes(input[16..20].try_into().unwrap()),
        u32::from_be_bytes(input[12..16].try_into().unwrap()),
        u32::from_be_bytes(input[8..12].try_into().unwrap()),
        u32::from_be_bytes(input[4..8].try_into().unwrap()),
        u32::from_be_bytes(input[0..4].try_into().unwrap()),
    ];

    let mut num_limbs = 8;
    while num_limbs > 0 && limbs[num_limbs - 1] == 0 {
        num_limbs -= 1;
    }

    let mut out_idx = output.len();
    
    // Exact constant for ceil(2^64 / 58)
    const MAGIC: u128 = 318047311615681925;

    while num_limbs > 0 {
        let mut rem = 0u64;
        
        for i in (0..num_limbs).rev() {
            let val = (rem << 32) | (limbs[i] as u64);
            
            // Barrett reduction perfectly replaces val / 58
            let q = ((val as u128 * MAGIC) >> 64) as u32;
            
            // Wrapping subtraction perfectly replaces val % 58
            rem = (val as u32).wrapping_sub(q.wrapping_mul(58)) as u64;
            limbs[i] = q;
        }
        
        if out_idx == 0 { 
            return Err(Error::OutputBufferTooSmall); 
        }
        out_idx -= 1;
        output[out_idx] = alphabet.encode[rem as usize];
        
        while num_limbs > 0 && limbs[num_limbs - 1] == 0 {
            num_limbs -= 1;
        }
    }

    for _ in 0..zeroes {
        if out_idx == 0 { 
            return Err(Error::OutputBufferTooSmall); 
        }
        out_idx -= 1;
        output[out_idx] = alphabet.encode[0];
    }
    
    let len = output.len() - out_idx;
    output.copy_within(out_idx.., 0);
    
    Ok(len)
}

pub fn decode_with_alphabet(input: &[u8], output: &mut [u8], alphabet: &Alphabet) -> Result<usize> {
    if input.is_empty() {
        return Ok(0);
    }

    let mut zeroes = 0;
    let zero_byte = alphabet.encode[0];
    let zero_mask = u64::from_le_bytes([zero_byte; 8]);

    while zeroes + 8 <= input.len() {
        // Load 8 bytes as a u64
        let chunk = u64::from_le_bytes(input[zeroes..zeroes+8].try_into().unwrap());
        
        // XOR with our zero mask: 0x00 if all match
        let diff = chunk ^ zero_mask;
        if diff == 0 {
            zeroes += 8;
        } else {
            // Use trailing_zeros / 8 to find exactly which byte failed
            zeroes += (diff.trailing_zeros() / 8) as usize;
            break;
        }
    }

    while zeroes < input.len() && input[zeroes] == zero_byte {
        zeroes += 1;
    }

    if zeroes == input.len() {
        if zeroes > output.len() {
            return Err(Error::OutputBufferTooSmall);
        }
        output[..zeroes].fill(0);
        return Ok(zeroes);
    }

    let mut limbs = [0u64; 64];
    let mut num_limbs = 1;

    const CHUNK_SIZE: usize = 10;
    const CHUNK_MUL: u64 = 430804206899405824; // 58^10

    let mut chunks = input[zeroes..].chunks_exact(CHUNK_SIZE);
    for chunk in &mut chunks {
        let mut chunk_val = 0u64;
        let mut error_sentinel = 0u8;
        for &byte in chunk {
            let val = alphabet.decode[byte as usize];
            error_sentinel |= val;
            chunk_val = (chunk_val << 6) - (chunk_val << 2) - (chunk_val << 1) + val as u64;
        }

        if error_sentinel == 0xff {
            for (idx, &byte) in chunk.iter().enumerate() {
                if alphabet.decode[byte as usize] == 0xff {
                    let index = zeroes + (input.len() - zeroes - chunks.remainder().len() - CHUNK_SIZE) + idx;
                    return Err(Error::InvalidCharacter { character: byte as char, index });
                }
            }
        }

        let mut carry = chunk_val as u128;
        let active_limbs = &mut limbs[..num_limbs];
        for limb in active_limbs {
            let res = (*limb as u128) * (CHUNK_MUL as u128) + carry;
            *limb = res as u64;
            carry = res >> 64;
        }
        while carry > 0 {
            if num_limbs >= limbs.len() {
                return Err(Error::OutputBufferTooSmall);
            }
            limbs[num_limbs] = carry as u64;
            carry >>= 64;
            num_limbs += 1;
        }
    }

    let remainder = chunks.remainder();
    if !remainder.is_empty() {
        let mut chunk_val = 0u64;
        let mut mul = 1u64;
        let mut error_sentinel = 0u8;
        for &byte in remainder {
            let val = alphabet.decode[byte as usize];
            error_sentinel |= val;
            chunk_val = (chunk_val << 6) - (chunk_val << 2) - (chunk_val << 1) + val as u64;
            mul *= 58;
        }

        if error_sentinel == 0xff {
            for (idx, &byte) in remainder.iter().enumerate() {
                if alphabet.decode[byte as usize] == 0xff {
                    let index = input.len() - remainder.len() + idx;
                    return Err(Error::InvalidCharacter { character: byte as char, index });
                }
            }
        }

        let mut carry = chunk_val as u128;
        let active_limbs = &mut limbs[..num_limbs];
        for limb in active_limbs {
            let res = (*limb as u128) * (mul as u128) + carry;
            *limb = res as u64;
            carry = res >> 64;
        }
        while carry > 0 {
            if num_limbs >= limbs.len() {
                return Err(Error::OutputBufferTooSmall);
            }
            limbs[num_limbs] = carry as u64;
            carry >>= 64;
            num_limbs += 1;
        }
    }

    // Convert limbs back to bytes (big-endian) without reverse()
    let last_limb = limbs[num_limbs - 1];
    let last_limb_bits = 64 - last_limb.leading_zeros();
    let last_limb_bytes = ((last_limb_bits + 7) / 8) as usize;
    let last_limb_bytes = last_limb_bytes.max(1);    
    let total_bytes = zeroes + (num_limbs - 1) * 8 + last_limb_bytes;
    if total_bytes > output.len() {
        return Err(Error::OutputBufferTooSmall);
    }

    output[..zeroes].fill(0);
    let mut out_idx = zeroes;
    
    // Write last limb (most significant)
    let mut val = last_limb;
    for i in (0..last_limb_bytes).rev() {
        output[out_idx + i] = (val & 0xFF) as u8;
        val >>= 8;
    }
    out_idx += last_limb_bytes;
    
    // Write remaining limbs in reverse order
    for i in (0..num_limbs - 1).rev() {
        let val = limbs[i];
        let bytes = val.to_be_bytes();
        output[out_idx..out_idx+8].copy_from_slice(&bytes);
        out_idx += 8;
    }

    Ok(total_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode() {
        let input = b"Hello World!";
        let mut output = [0u8; 64];
        let len = encode(input, &mut output).unwrap();
        assert_eq!(&output[..len], b"2NEpo7TZRRrLZSi2U");
    }

    #[test]
    fn test_decode() {
        let input = b"2NEpo7TZRRrLZSi2U";
        let mut output = [0u8; 64];
        let len = decode(input, &mut output).unwrap();
        assert_eq!(&output[..len], b"Hello World!");
    }

    #[test]
    fn test_zeroes() {
        let input = [0, 0, 1];
        let mut output = [0u8; 64];
        let len = encode(&input, &mut output).unwrap();
        assert_eq!(&output[..len], b"112");

        let mut decoded = [0u8; 64];
        let dlen = decode(&output[..len], &mut decoded).unwrap();
        assert_eq!(&decoded[..dlen], &input);
    }

    #[test]
    fn test_all_zeroes() {
        let input = [0, 0, 0];
        let mut output = [0u8; 64];
        let len = encode(&input, &mut output).unwrap();
        assert_eq!(&output[..len], b"111");

        let mut decoded = [0u8; 64];
        let dlen = decode(&output[..len], &mut decoded).unwrap();
        assert_eq!(&decoded[..dlen], &input);
    }

    #[test]
    fn test_invalid_char() {
        let input = b"112IOl";
        let mut output = [0u8; 64];
        let res = decode(input, &mut output);
        assert!(matches!(res, Err(Error::InvalidCharacter { .. })));
    }

    #[test]
    fn test_buffer_too_small() {
        let input = b"Hello World!";
        let mut output = [0u8; 5];
        let res = encode(input, &mut output);
        assert!(matches!(res, Err(Error::OutputBufferTooSmall)));

        let input_b58 = b"2NEpo7TZRRrLZSi2U";
        let mut output_bytes = [0u8; 5];
        let res = decode(input_b58, &mut output_bytes);
        assert!(matches!(res, Err(Error::OutputBufferTooSmall)));
    }

    #[test]
    fn test_large_input() {
        let input = [0xffu8; 32]; // 256 bits
        let mut output = [0u8; 128];
        let len = encode(&input, &mut output).unwrap();
        
        let mut decoded = [0u8; 128];
        let dlen = decode(&output[..len], &mut decoded).unwrap();
        assert_eq!(&decoded[..dlen], &input);
    }
}
