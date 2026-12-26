use crate::types::ModelArchMetadata;
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::Path;

const GGUF_MAGIC: &[u8; 4] = b"GGUF";
const MAX_GGUF_KV_SCAN: u64 = 512;
const MAX_STRING_BYTES: u64 = 64 * 1024;
const MAX_SAFETENSORS_HEADER_BYTES: u64 = 64 * 1024 * 1024;

fn read_u8<R: Read>(r: &mut R) -> Option<u8> {
    let mut b = [0u8; 1];
    r.read_exact(&mut b).ok()?;
    Some(b[0])
}

fn read_u32<R: Read>(r: &mut R) -> Option<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b).ok()?;
    Some(u32::from_le_bytes(b))
}

fn read_u64<R: Read>(r: &mut R) -> Option<u64> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b).ok()?;
    Some(u64::from_le_bytes(b))
}

fn read_gguf_string<R: Read>(r: &mut R) -> Option<String> {
    let len = read_u64(r)?;
    if len > MAX_STRING_BYTES {
        return None;
    }
    let mut buf = vec![0u8; len as usize];
    r.read_exact(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn skip_bytes<R: Read>(r: &mut R, n: u64) -> Option<()> {
    let mut remaining = n;
    let mut scratch = [0u8; 1024];
    while remaining > 0 {
        let step = remaining.min(scratch.len() as u64) as usize;
        r.read_exact(&mut scratch[..step]).ok()?;
        remaining -= step as u64;
    }
    Some(())
}

#[derive(Debug)]
enum GgufVal {
    Uint(u64),
    Str(String),
    Other,
}

fn read_gguf_value<R: Read>(r: &mut R, vtype: u32, depth: u8) -> Option<GgufVal> {
    if depth > 4 {
        return None;
    }
    match vtype {
        0 => Some(GgufVal::Uint(u64::from(read_u8(r)?))), // UINT8
        1 => {
            let _ = read_u8(r)?;
            Some(GgufVal::Other)
        } // INT8
        2 => {
            let mut b = [0u8; 2];
            r.read_exact(&mut b).ok()?;
            Some(GgufVal::Uint(u64::from(u16::from_le_bytes(b))))
        } // UINT16
        3 => {
            skip_bytes(r, 2)?;
            Some(GgufVal::Other)
        } // INT16
        4 => Some(GgufVal::Uint(u64::from(read_u32(r)?))), // UINT32
        5 | 6 => {
            skip_bytes(r, 4)?;
            Some(GgufVal::Other)
        } // INT32 / FLOAT32
        7 => {
            let _ = read_u8(r)?;
            Some(GgufVal::Other)
        } // BOOL
        8 => Some(GgufVal::Str(read_gguf_string(r)?)),    // STRING
        9 => {
            // ARRAY: elem_type(u32), count(u64)
            let elem_type = read_u32(r)?;
            let count = read_u64(r)?;
            if count > 262_144 {
                return None;
            }
            for _ in 0..count {
                let _ = read_gguf_value(r, elem_type, depth + 1)?;
            }
            Some(GgufVal::Other)
        }
        10 => Some(GgufVal::Uint(read_u64(r)?)), // UINT64
        11 | 12 => {
            skip_bytes(r, 8)?;
            Some(GgufVal::Other)
        } // INT64 / FLOAT64
        _ => None,
    }
}

fn gguf_file_type_label(ft: u64) -> Option<&'static str> {
    match ft {
        0 => Some("F32"),
        1 => Some("F16"),
        2 => Some("Q4_0"),
        3 => Some("Q4_1"),
        7 => Some("Q8_0"),
        8 => Some("Q5_0"),
        9 => Some("Q5_1"),
        10 => Some("Q2_K"),
        11 => Some("Q3_K_S"),
        12 => Some("Q3_K_M"),
        13 => Some("Q3_K_L"),
        14 => Some("Q4_K_S"),
        15 => Some("Q4_K_M"),
        16 => Some("Q5_K_S"),
        17 => Some("Q5_K_M"),
        18 => Some("Q6_K"),
        19 => Some("IQ2_XXS"),
        20 => Some("IQ2_XS"),
        21 => Some("Q2_K_S"),
        22 => Some("IQ3_XS"),
        23 => Some("IQ3_XXS"),
        24 => Some("IQ1_S"),
        25 => Some("IQ4_NL"),
        26 => Some("IQ3_S"),
        27 => Some("IQ3_M"),
        28 => Some("IQ2_S"),
        29 => Some("IQ2_M"),
        30 => Some("IQ4_XS"),
        31 => Some("IQ1_M"),
        32 => Some("BF16"),
        _ => None,
    }
}

/// Validates GGUF magic bytes (`"GGUF"`) and extracts real model architecture metadata
/// directly from the binary header. Never trusts file extensions blindly.
pub fn inspect_gguf_file(path: &Path) -> Option<ModelArchMetadata> {
    let file = File::open(path).ok()?;
    let mut r = BufReader::new(file);
    let mut magic = [0u8; 4];
    r.read_exact(&mut magic).ok()?;
    if &magic != GGUF_MAGIC {
        return None;
    }
    let version = read_u32(&mut r)?;
    if !(1..=4).contains(&version) {
        return None;
    }
    let _tensor_count = read_u64(&mut r)?;
    let kv_count = read_u64(&mut r)?;

    let mut arch: Option<String> = None;
    let mut quant: Option<String> = None;
    let mut ctx: Option<u32> = None;
    let mut layers: Option<u32> = None;
    let mut kv_heads: Option<u32> = None;
    let mut attn_heads: Option<u32> = None;
    let mut embd: Option<u32> = None;
    let mut key_len: Option<u32> = None;

    for _ in 0..kv_count.min(MAX_GGUF_KV_SCAN) {
        let Some(key) = read_gguf_string(&mut r) else {
            break;
        };
        let Some(vtype) = read_u32(&mut r) else {
            break;
        };
        let Some(val) = read_gguf_value(&mut r, vtype, 0) else {
            break;
        };
        match (key.as_str(), val) {
            ("general.architecture", GgufVal::Str(s)) => arch = Some(s),
            ("general.file_type", GgufVal::Uint(ft)) => {
                if let Some(lbl) = gguf_file_type_label(ft) {
                    quant = Some(lbl.to_string());
                }
            }
            (k, GgufVal::Uint(v)) if k.ends_with(".context_length") => {
                ctx = u32::try_from(v).ok();
            }
            (k, GgufVal::Uint(v)) if k.ends_with(".block_count") => {
                layers = u32::try_from(v).ok();
            }
            (k, GgufVal::Uint(v)) if k.ends_with(".attention.head_count_kv") => {
                kv_heads = u32::try_from(v).ok();
            }
            (k, GgufVal::Uint(v)) if k.ends_with(".attention.head_count") => {
                attn_heads = u32::try_from(v).ok();
            }
            (k, GgufVal::Uint(v)) if k.ends_with(".embedding_length") => {
                embd = u32::try_from(v).ok();
            }
            (k, GgufVal::Uint(v)) if k.ends_with(".attention.key_length") => {
                key_len = u32::try_from(v).ok();
            }
            _ => {}
        }
    }

    let head_dim = key_len.or_else(|| match (embd, attn_heads) {
        (Some(e), Some(h)) if h > 0 => Some(e / h),
        _ => None,
    });

    Some(ModelArchMetadata {
        format: "gguf".into(),
        family: arch,
        parameter_size: None,
        quantization: quant,
        context_length: ctx,
        num_layers: layers,
        num_kv_heads: kv_heads.or(attn_heads),
        head_dim,
    })
}

/// Validates a `.safetensors` binary header (little-endian u64 JSON byte length followed by `{`).
pub fn is_valid_safetensors_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    let file_len = meta.len();
    if file_len < 10 {
        return false;
    }
    let Ok(mut f) = File::open(path) else {
        return false;
    };
    let mut hdr_len_bytes = [0u8; 8];
    if f.read_exact(&mut hdr_len_bytes).is_err() {
        return false;
    }
    let hdr_len = u64::from_le_bytes(hdr_len_bytes);
    if !(2..=MAX_SAFETENSORS_HEADER_BYTES).contains(&hdr_len) || hdr_len + 8 > file_len {
        return false;
    }
    let mut first = [0u8; 1];
    f.read_exact(&mut first).is_ok() && first[0] == b'{'
}

/// Parses a Hugging Face / MLX `config.json` to extract architecture & quantization metadata.
pub fn inspect_hf_config_json(path: &Path) -> Option<ModelArchMetadata> {
    let raw = fs::read_to_string(path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let obj = val.as_object()?;

    let family = obj
        .get("model_type")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let num_layers = obj
        .get("num_hidden_layers")
        .or_else(|| obj.get("n_layer"))
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok());
    let attn_heads = obj
        .get("num_attention_heads")
        .or_else(|| obj.get("n_head"))
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok());
    let num_kv_heads = obj
        .get("num_key_value_heads")
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok())
        .or(attn_heads);
    let hidden_size = obj
        .get("hidden_size")
        .or_else(|| obj.get("n_embd"))
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok());
    let head_dim = obj
        .get("head_dim")
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok())
        .or_else(|| match (hidden_size, attn_heads) {
            (Some(h), Some(a)) if a > 0 => Some(h / a),
            _ => None,
        });
    let context_length = obj
        .get("max_position_embeddings")
        .or_else(|| obj.get("n_positions"))
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok());

    let quantization = obj
        .get("quantization")
        .or_else(|| obj.get("quantization_config"))
        .and_then(|q| q.as_object())
        .and_then(|q| {
            let bits = q.get("bits").and_then(|b| b.as_u64());
            let group = q.get("group_size").and_then(|g| g.as_u64());
            match (bits, group) {
                (Some(b), Some(g)) => Some(format!("{b}-bit (g{g})")),
                (Some(b), None) => Some(format!("{b}-bit")),
                _ => q
                    .get("quant_method")
                    .and_then(|m| m.as_str())
                    .map(str::to_string),
            }
        });

    if family.is_none() && num_layers.is_none() && hidden_size.is_none() {
        return None;
    }

    Some(ModelArchMetadata {
        format: "safetensors".into(),
        family,
        parameter_size: None,
        quantization,
        context_length,
        num_layers,
        num_kv_heads,
        head_dim,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_str(buf: &mut Vec<u8>, s: &str) {
        buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
        buf.extend_from_slice(s.as_bytes());
    }

    #[test]
    fn parses_real_gguf_header_and_rejects_fake_extension() {
        let dir = std::env::temp_dir().join(format!("exis-gguf-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");

        // Fake .gguf file with plain text MUST be rejected
        let fake = dir.join("fake.gguf");
        fs::write(&fake, b"not a gguf model file at all").expect("write fake");
        assert!(inspect_gguf_file(&fake).is_none());

        // Real GGUF v3 binary header
        let real = dir.join("qwen2.5-7b-q4_k_m.gguf");
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"GGUF");
        bytes.extend_from_slice(&3u32.to_le_bytes()); // version 3
        bytes.extend_from_slice(&0u64.to_le_bytes()); // tensor count
        bytes.extend_from_slice(&6u64.to_le_bytes()); // 6 metadata KVs

        // 1. general.architecture = "qwen2"
        write_str(&mut bytes, "general.architecture");
        bytes.extend_from_slice(&8u32.to_le_bytes());
        write_str(&mut bytes, "qwen2");
        // 2. general.file_type = 15 (Q4_K_M)
        write_str(&mut bytes, "general.file_type");
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&15u32.to_le_bytes());
        // 3. qwen2.block_count = 28
        write_str(&mut bytes, "qwen2.block_count");
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&28u32.to_le_bytes());
        // 4. qwen2.attention.head_count = 28
        write_str(&mut bytes, "qwen2.attention.head_count");
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&28u32.to_le_bytes());
        // 5. qwen2.attention.head_count_kv = 4
        write_str(&mut bytes, "qwen2.attention.head_count_kv");
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&4u32.to_le_bytes());
        // 6. qwen2.embedding_length = 3584 -> head_dim = 128
        write_str(&mut bytes, "qwen2.embedding_length");
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&3584u32.to_le_bytes());

        let mut f = File::create(&real).expect("create gguf");
        f.write_all(&bytes).expect("write gguf");

        let meta = inspect_gguf_file(&real).expect("parse gguf");
        assert_eq!(meta.format, "gguf");
        assert_eq!(meta.family.as_deref(), Some("qwen2"));
        assert_eq!(meta.quantization.as_deref(), Some("Q4_K_M"));
        assert_eq!(meta.num_layers, Some(28));
        assert_eq!(meta.num_kv_heads, Some(4));
        assert_eq!(meta.head_dim, Some(128));

        // Safetensors header verification
        let st = dir.join("model.safetensors");
        let hdr = br#"{"__metadata__":{"format":"pt"}}"#;
        let mut st_bytes = Vec::new();
        st_bytes.extend_from_slice(&(hdr.len() as u64).to_le_bytes());
        st_bytes.extend_from_slice(hdr);
        fs::write(&st, &st_bytes).expect("write safetensors");
        assert!(is_valid_safetensors_file(&st));
        assert!(!is_valid_safetensors_file(&fake));

        let _ = fs::remove_dir_all(&dir);
    }
}
