//! Compresor gzip (RFC 1952) y DEFLATE (RFC 1951, Huffman fijo + LZ77) sin dependencias.

/// Comprime `data` en formato gzip estándar.
pub fn compress(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 2 + 24);
    // Cabecera gzip de 10 bytes (determinista: mtime = 0, OS = 255).
    out.extend_from_slice(&[0x1F, 0x8B, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xFF]);

    let mut bw = BitWriter::new(&mut out);
    bw.write_bits(1, 1); // BFINAL = 1
    bw.write_bits(1, 2); // BTYPE = 01 (Huffman fijo)

    const WIN: usize = 32_768;
    const HASH_BITS: usize = 15;
    const HASH_SIZE: usize = 1 << HASH_BITS;
    let mut head = vec![usize::MAX; HASH_SIZE];
    let mut prev = vec![usize::MAX; data.len()];

    let hash3 = |pos: usize| -> usize {
        ((usize::from(data[pos]) << 10)
            ^ (usize::from(data[pos + 1]) << 5)
            ^ usize::from(data[pos + 2]))
            & (HASH_SIZE - 1)
    };

    let mut i = 0usize;
    while i < data.len() {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;

        if i + 3 <= data.len() {
            let h = hash3(i);
            let mut cur = head[h];
            prev[i] = cur;
            head[h] = i;

            let max_len = (data.len() - i).min(258);
            let mut steps = 0usize;
            while cur != usize::MAX && i - cur <= WIN && steps < 24 {
                if (best_len == 0 || (best_len < max_len && data[cur + best_len] == data[i + best_len]))
                    && data[cur] == data[i]
                    && data[cur + 1] == data[i + 1]
                    && data[cur + 2] == data[i + 2]
                {
                    let mut len = 3usize;
                    while len < max_len && data[cur + len] == data[i + len] {
                        len += 1;
                    }
                    if len > best_len {
                        best_len = len;
                        best_dist = i - cur;
                        if best_len == max_len {
                            break;
                        }
                    }
                }
                cur = prev[cur];
                steps += 1;
            }
        }

        if best_len >= 3 {
            emit_match(&mut bw, best_len, best_dist);
            let end = (i + best_len).min(data.len().saturating_sub(2));
            for pos in (i + 1)..end {
                let h = hash3(pos);
                prev[pos] = head[h];
                head[h] = pos;
            }
            i += best_len;
        } else {
            emit_lit_len(&mut bw, u16::from(data[i]));
            i += 1;
        }
    }

    emit_lit_len(&mut bw, 256); // Fin de bloque
    bw.flush();

    out.extend_from_slice(&crc32(data).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

struct BitWriter<'a> {
    out: &'a mut Vec<u8>,
    buf: u32,
    bits: u8,
}

impl<'a> BitWriter<'a> {
    fn new(out: &'a mut Vec<u8>) -> Self {
        Self { out, buf: 0, bits: 0 }
    }

    fn write_bits(&mut self, val: u32, len: u8) {
        self.buf |= (val & ((1u32 << len) - 1)) << self.bits;
        self.bits += len;
        while self.bits >= 8 {
            self.out.push((self.buf & 0xFF) as u8);
            self.buf >>= 8;
            self.bits -= 8;
        }
    }

    fn write_huffman(&mut self, code: u16, len: u8) {
        let rev = (code.reverse_bits()) >> (16 - len);
        self.write_bits(u32::from(rev), len);
    }

    fn flush(self) {
        if self.bits > 0 {
            self.out.push((self.buf & 0xFF) as u8);
        }
    }
}

fn emit_lit_len(bw: &mut BitWriter<'_>, sym: u16) {
    match sym {
        0..=143 => bw.write_huffman(0x30 + sym, 8),
        144..=255 => bw.write_huffman(0x190 + (sym - 144), 9),
        256..=279 => bw.write_huffman(sym - 256, 7),
        280..=287 => bw.write_huffman(0xC0 + (sym - 280), 8),
        _ => unreachable!(),
    }
}

fn emit_match(bw: &mut BitWriter<'_>, len: usize, dist: usize) {
    const LEN_BASE: [u16; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u8; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [u16; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u8; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];

    let l_idx = match LEN_BASE.binary_search(&(len as u16)) {
        Ok(idx) => idx,
        Err(idx) => idx - 1,
    };
    emit_lit_len(bw, 257 + l_idx as u16);
    if LEN_EXTRA[l_idx] > 0 {
        bw.write_bits((len - usize::from(LEN_BASE[l_idx])) as u32, LEN_EXTRA[l_idx]);
    }

    let d_idx = match DIST_BASE.binary_search(&(dist as u16)) {
        Ok(idx) => idx,
        Err(idx) => idx - 1,
    };
    bw.write_huffman(d_idx as u16, 5);
    if DIST_EXTRA[d_idx] > 0 {
        bw.write_bits((dist - usize::from(DIST_BASE[d_idx])) as u32, DIST_EXTRA[d_idx]);
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::compress;

    #[test]
    fn gzip_roundtrip_and_shrinks_repetitive_data() {
        let mut raw = Vec::new();
        for i in 0..200 {
            raw.extend_from_slice(format!("export function f{i}() {{ return {i} + 1; }}\n").as_bytes());
        }
        let gz = compress(&raw);
        assert_eq!(&gz[..2], &[0x1F, 0x8B]);
        assert!(gz.len() < raw.len() / 2, "gz={} raw={}", gz.len(), raw.len());

        let mut child = std::process::Command::new("node")
            .args([
                "-e",
                "const z=require('zlib'), fs=require('fs'); const out=z.gunzipSync(fs.readFileSync(0)); process.stdout.write(out);",
            ])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::Write;
        child.stdin.take().unwrap().write_all(&gz).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, raw);
    }
}
