use crate::span::SourceFile;

#[derive(Debug, Clone)]
pub struct SourceMapEntry {
    pub wasm_offset: u32,
    pub file_id: u32,
    pub line: u32,
    pub col: u32,
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode_vlq(mut val: i64, out: &mut String) {
    let mut vlq = if val < 0 {
        val = -val;
        ((val as u64) << 1) | 1
    } else {
        (val as u64) << 1
    };
    loop {
        let mut digit = (vlq & 0x1F) as u8;
        vlq >>= 5;
        if vlq > 0 {
            digit |= 0x20;
        }
        out.push(B64[digit as usize] as char);
        if vlq == 0 {
            break;
        }
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `names` son los nombres que se escriben en el mapa: los de `sources` llevan la ruta del equipo.
pub fn generate_v3(
    wasm_file: &str,
    sources: &[SourceFile],
    names: &[String],
    entries: &[SourceMapEntry],
) -> String {
    let mut mappings = String::new();
    let mut prev_col = 0i64;
    let mut prev_src = 0i64;
    let mut prev_line = 0i64;
    let mut prev_scol = 0i64;

    let mut first = true;
    for e in entries {
        if e.line == 0 {
            continue;
        }
        if !first {
            mappings.push(',');
        }
        first = false;
        let gen_col = e.wasm_offset as i64;
        let src_idx = e.file_id as i64;
        let src_line = (e.line - 1) as i64;
        let src_col = e.col.saturating_sub(1) as i64;

        encode_vlq(gen_col - prev_col, &mut mappings);
        encode_vlq(src_idx - prev_src, &mut mappings);
        encode_vlq(src_line - prev_line, &mut mappings);
        encode_vlq(src_col - prev_scol, &mut mappings);

        prev_col = gen_col;
        prev_src = src_idx;
        prev_line = src_line;
        prev_scol = src_col;
    }

    let src_names: Vec<String> = if sources.is_empty() {
        vec![json_escape("main.rt")]
    } else {
        names.iter().map(|n| json_escape(n)).collect()
    };
    let src_contents: Vec<String> = if sources.is_empty() {
        vec![json_escape("")]
    } else {
        sources.iter().map(|s| json_escape(&s.src)).collect()
    };

    format!(
        "{{\n  \"version\": 3,\n  \"file\": {},\n  \"sources\": [{}],\n  \"sourcesContent\": [{}],\n  \"names\": [],\n  \"mappings\": {}\n}}\n",
        json_escape(wasm_file),
        src_names.join(", "),
        src_contents.join(", "),
        json_escape(&mappings)
    )
}
