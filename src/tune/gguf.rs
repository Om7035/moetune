use anyhow::{bail, Result};
use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct GgufHeader {
    pub param_count: u64,
    pub layer_count: u32,
    pub expert_count: u32,
    pub quantization: String,
}

pub fn parse_gguf(path: &Path) -> Result<GgufHeader> {
    let mut file = File::open(path)?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;

    if magic != [0x47, 0x47, 0x55, 0x46] {
        bail!("not a valid GGUF file (invalid magic bytes)")
    }

    // Read version
    let mut version_bytes = [0u8; 4];
    file.read_exact(&mut version_bytes)?;
    let _version = u32::from_le_bytes(version_bytes);

    // Read KV store length and tensor count
    let mut kv_len_bytes = [0u8; 8];
    file.read_exact(&mut kv_len_bytes)?;
    let kv_len = u64::from_le_bytes(kv_len_bytes);

    let mut tensor_count_bytes = [0u8; 8];
    file.read_exact(&mut tensor_count_bytes)?;
    let _tensor_count = u64::from_le_bytes(tensor_count_bytes);

    // Parse KV pairs
    let kv_pairs = read_kv_pairs(&mut file, kv_len as usize)?;

    // Extract relevant metadata
    let param_count = extract_u64(&kv_pairs, &["gpt.params", "llama.params"]).unwrap_or(0);
    let layer_count =
        extract_u32(&kv_pairs, &["gpt.block_count", "llama.block_count"]).unwrap_or(0);
    let expert_count = extract_u32(&kv_pairs, &["gpt.expert_count", "llama.expert_count"])
        .or_else(|| {
            // For non-MoE models, expert count is 1
            if param_count > 0 {
                Some(1)
            } else {
                None
            }
        })
        .unwrap_or(1);

    let quantization = kv_pairs
        .get("general.quantization_version")
        .or_else(|| kv_pairs.get("quantization"))
        .cloned()
        .unwrap_or_else(|| "unknown".to_string());

    Ok(GgufHeader {
        param_count,
        layer_count,
        expert_count,
        quantization,
    })
}

fn read_kv_pairs(file: &mut File, num_pairs: usize) -> Result<std::collections::HashMap<String, String>> {
    use std::collections::HashMap;

    let mut pairs = HashMap::new();

    for _ in 0..num_pairs {
        // Read key length
        let mut key_len_bytes = [0u8; 4];
        file.read_exact(&mut key_len_bytes)?;
        let key_len = u32::from_le_bytes(key_len_bytes) as usize;

        // Read key string
        let mut key_buf = vec![0u8; key_len];
        file.read_exact(&mut key_buf)?;
        let key = String::from_utf8(key_buf)?;

        // Read value type
        let mut value_type_bytes = [0u8; 4];
        file.read_exact(&mut value_type_bytes)?;
        let value_type = u32::from_le_bytes(value_type_bytes);

        // Read value based on type (simplified)
        let value_str = match value_type {
            0 => {
                // uint8
                let mut b = [0u8; 1];
                file.read_exact(&mut b)?;
                b[0].to_string()
            }
            1 => {
                // int8
                let mut b = [0u8; 1];
                file.read_exact(&mut b)?;
                (b[0] as i8).to_string()
            }
            2 => {
                // uint16
                let mut bytes = [0u8; 2];
                file.read_exact(&mut bytes)?;
                u16::from_le_bytes(bytes).to_string()
            }
            3 => {
                // int16
                let mut bytes = [0u8; 2];
                file.read_exact(&mut bytes)?;
                i16::from_le_bytes(bytes).to_string()
            }
            4 => {
                // uint32
                let mut bytes = [0u8; 4];
                file.read_exact(&mut bytes)?;
                u32::from_le_bytes(bytes).to_string()
            }
            5 => {
                // int32
                let mut bytes = [0u8; 4];
                file.read_exact(&mut bytes)?;
                i32::from_le_bytes(bytes).to_string()
            }
            6 => {
                // float32
                let mut bytes = [0u8; 4];
                file.read_exact(&mut bytes)?;
                f32::from_le_bytes(bytes).to_string()
            }
            7 => {
                // float64
                let mut bytes = [0u8; 8];
                file.read_exact(&mut bytes)?;
                f64::from_le_bytes(bytes).to_string()
            }
            8 => {
                // bool
                let mut b = [0u8; 1];
                file.read_exact(&mut b)?;
                (b[0] != 0).to_string()
            }
            9 => {
                // string (length u32 + data)
                let mut len_bytes = [0u8; 4];
                file.read_exact(&mut len_bytes)?;
                let len = u32::from_le_bytes(len_bytes) as usize;
                let mut buf = vec![0u8; len];
                file.read_exact(&mut buf)?;
                String::from_utf8(buf)?
            }
            10 => {
                // uint64
                let mut bytes = [0u8; 8];
                file.read_exact(&mut bytes)?;
                u64::from_le_bytes(bytes).to_string()
            }
            11 => {
                // int64
                let mut bytes = [0u8; 8];
                file.read_exact(&mut bytes)?;
                i64::from_le_bytes(bytes).to_string()
            }
            _ => {
                // Unknown type, skip (conservative: read 0 bytes, value is empty)
                String::new()
            }
        };

        pairs.insert(key, value_str);
    }

    Ok(pairs)
}

fn extract_u64(
    pairs: &std::collections::HashMap<String, String>,
    keys: &[&str],
) -> Option<u64> {
    for key in keys {
        if let Some(val) = pairs.get(*key) {
            if let Ok(num) = val.parse::<u64>() {
                return Some(num);
            }
        }
    }
    None
}

fn extract_u32(
    pairs: &std::collections::HashMap<String, String>,
    keys: &[&str],
) -> Option<u32> {
    for key in keys {
        if let Some(val) = pairs.get(*key) {
            if let Ok(num) = val.parse::<u32>() {
                return Some(num);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_gguf_minimal() {
        // Create a minimal valid GGUF file in memory
        let mut data = Vec::new();

        // Magic: GGUF
        data.extend_from_slice(&[0x47, 0x47, 0x55, 0x46]);

        // Version: 3
        data.extend_from_slice(&3u32.to_le_bytes());

        // KV store length: 0 (no KV pairs for this test)
        data.extend_from_slice(&0u64.to_le_bytes());

        // Tensor count: 0
        data.extend_from_slice(&0u64.to_le_bytes());

        // Write to a temp file
        use std::io::Write;
        let temp_path = std::env::temp_dir().join("test_gguf.gguf");
        let mut f = std::fs::File::create(&temp_path).unwrap();
        f.write_all(&data).unwrap();
        drop(f);

        // Parse it
        let result = parse_gguf(&temp_path);
        assert!(result.is_ok());

        let header = result.unwrap();
        assert_eq!(header.param_count, 0);
        assert_eq!(header.layer_count, 0);
        assert_eq!(header.expert_count, 1);

        // Cleanup
        std::fs::remove_file(&temp_path).ok();
    }
}
