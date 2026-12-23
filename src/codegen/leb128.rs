/// Codificación LEB128 sin signo para u32 según WebAssembly 1.0.
pub fn write_u32(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Codificación LEB128 con signo para i32 según WebAssembly 1.0.
pub fn write_i32(out: &mut Vec<u8>, mut value: i32) {
    loop {
        let byte = (value & 0x7F) as u8;
        value >>= 7;
        let done = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        } else {
            out.push(byte | 0x80);
        }
    }
}

/// Codificación LEB128 con signo para i64 según WebAssembly 1.0.
pub fn write_i64(out: &mut Vec<u8>, mut value: i64) {
    loop {
        let byte = (value & 0x7F) as u8;
        value >>= 7;
        let done = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        } else {
            out.push(byte | 0x80);
        }
    }
}

pub fn write_f32(out: &mut Vec<u8>, value: f32) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub fn write_f64(out: &mut Vec<u8>, value: f64) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub fn write_name(out: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    write_u32(out, bytes.len() as u32);
    out.extend_from_slice(bytes);
}

pub fn write_vec_bytes(out: &mut Vec<u8>, payload: &[u8]) {
    write_u32(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc_u32(v: u32) -> Vec<u8> {
        let mut b = Vec::new();
        write_u32(&mut b, v);
        b
    }

    fn enc_i32(v: i32) -> Vec<u8> {
        let mut b = Vec::new();
        write_i32(&mut b, v);
        b
    }

    fn enc_i64(v: i64) -> Vec<u8> {
        let mut b = Vec::new();
        write_i64(&mut b, v);
        b
    }

    #[test]
    fn leb128_edge_cases() {
        assert_eq!(enc_u32(0), vec![0x00]);
        assert_eq!(enc_u32(127), vec![0x7F]);
        assert_eq!(enc_u32(128), vec![0x80, 0x01]);
        assert_eq!(enc_u32(624485), vec![0xE5, 0x8E, 0x26]);

        assert_eq!(enc_i32(0), vec![0x00]);
        assert_eq!(enc_i32(-1), vec![0x7F]);
        assert_eq!(enc_i32(63), vec![0x3F]);
        assert_eq!(enc_i32(64), vec![0xC0, 0x00]);
        assert_eq!(enc_i32(-64), vec![0x40]);
        assert_eq!(enc_i32(-65), vec![0xBF, 0x7F]);
        assert_eq!(enc_i32(i32::MIN), vec![0x80, 0x80, 0x80, 0x80, 0x78]);
        assert_eq!(enc_i32(i32::MAX), vec![0xFF, 0xFF, 0xFF, 0xFF, 0x07]);

        assert_eq!(
            enc_i64(i64::MIN),
            vec![0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x7F]
        );
        assert_eq!(
            enc_i64(i64::MAX),
            vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]
        );
    }
}
