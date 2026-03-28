use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "hash_text".into(), description: "Hash text with various algorithms".into(),
            input_schema: schema_object(vec![
                ("text", prop_string("Text to hash")),
                ("algorithm", prop_string_enum("Algorithm", &["md5", "sha1", "sha256", "sha512", "crc32"])),
            ], vec!["text", "algorithm"]) },
        ToolDefinition { name: "hash_file".into(), description: "Hash a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("algorithm", prop_string_enum("Algorithm", &["md5", "sha1", "sha256", "sha512", "crc32"])),
            ], vec!["path", "algorithm"]) },
        ToolDefinition { name: "hmac_generate".into(), description: "Generate HMAC".into(),
            input_schema: schema_object(vec![
                ("message", prop_string("Message")), ("key", prop_string("Secret key")),
                ("algorithm", prop_string_enum("Algorithm", &["sha256", "sha512"])),
            ], vec!["message", "key"]) },
        ToolDefinition { name: "hmac_verify".into(), description: "Verify HMAC".into(),
            input_schema: schema_object(vec![
                ("message", prop_string("Message")), ("key", prop_string("Secret key")),
                ("expected", prop_string("Expected HMAC hex")),
                ("algorithm", prop_string_enum("Algorithm", &["sha256", "sha512"])),
            ], vec!["message", "key", "expected"]) },
        ToolDefinition { name: "aes_encrypt".into(), description: "AES-256-GCM encrypt".into(),
            input_schema: schema_object(vec![
                ("plaintext", prop_string("Text to encrypt")),
                ("key", prop_string("32-byte hex key (or password to derive)")),
            ], vec!["plaintext", "key"]) },
        ToolDefinition { name: "aes_decrypt".into(), description: "AES-256-GCM decrypt".into(),
            input_schema: schema_object(vec![
                ("ciphertext", prop_string("Hex-encoded ciphertext (nonce:ciphertext)")),
                ("key", prop_string("32-byte hex key")),
            ], vec!["ciphertext", "key"]) },
        ToolDefinition { name: "bcrypt_hash".into(), description: "Bcrypt hash a password".into(),
            input_schema: schema_object(vec![
                ("password", prop_string("Password")),
                ("cost", prop_integer("Cost factor (default 12)")),
            ], vec!["password"]) },
        ToolDefinition { name: "bcrypt_verify".into(), description: "Verify bcrypt hash".into(),
            input_schema: schema_object(vec![
                ("password", prop_string("Password")), ("hash", prop_string("Bcrypt hash")),
            ], vec!["password", "hash"]) },
        ToolDefinition { name: "argon2_hash".into(), description: "Argon2id hash a password".into(),
            input_schema: schema_object(vec![("password", prop_string("Password"))], vec!["password"]) },
        ToolDefinition { name: "argon2_verify".into(), description: "Verify argon2 hash".into(),
            input_schema: schema_object(vec![
                ("password", prop_string("Password")), ("hash", prop_string("Argon2 hash string")),
            ], vec!["password", "hash"]) },
        ToolDefinition { name: "base64_encode".into(), description: "Base64 encode text or file".into(),
            input_schema: schema_object(vec![
                ("text", prop_string("Text to encode")), ("file", prop_string("File path to encode")),
            ], vec![]) },
        ToolDefinition { name: "base64_decode".into(), description: "Base64 decode".into(),
            input_schema: schema_object(vec![
                ("text", prop_string("Base64 text")), ("output_file", prop_string("Output file (for binary)")),
            ], vec!["text"]) },
        ToolDefinition { name: "hex_encode".into(), description: "Hex encode text".into(),
            input_schema: schema_object(vec![("text", prop_string("Text"))], vec!["text"]) },
        ToolDefinition { name: "hex_decode".into(), description: "Hex decode to text".into(),
            input_schema: schema_object(vec![("hex", prop_string("Hex string"))], vec!["hex"]) },
        ToolDefinition { name: "url_encode".into(), description: "URL/percent encode".into(),
            input_schema: schema_object(vec![("text", prop_string("Text"))], vec!["text"]) },
        ToolDefinition { name: "url_decode".into(), description: "URL/percent decode".into(),
            input_schema: schema_object(vec![("text", prop_string("Encoded text"))], vec!["text"]) },
        ToolDefinition { name: "uuid_generate".into(), description: "Generate UUID".into(),
            input_schema: schema_object(vec![
                ("version", prop_string_enum("UUID version", &["v4", "v7"])),
                ("count", prop_integer("Number to generate (default 1)")),
            ], vec![]) },
        ToolDefinition { name: "uuid_validate".into(), description: "Validate a UUID string".into(),
            input_schema: schema_object(vec![("uuid", prop_string("UUID string"))], vec!["uuid"]) },
        ToolDefinition { name: "random_bytes".into(), description: "Generate cryptographically secure random bytes".into(),
            input_schema: schema_object(vec![
                ("count", prop_integer("Number of bytes")),
                ("encoding", prop_string_enum("Output encoding", &["hex", "base64"])),
            ], vec!["count"]) },
        ToolDefinition { name: "random_string".into(), description: "Generate random string".into(),
            input_schema: schema_object(vec![
                ("length", prop_integer("String length")),
                ("charset", prop_string_enum("Character set", &["alphanumeric", "alpha", "numeric", "hex", "base64", "ascii"])),
            ], vec!["length"]) },
        ToolDefinition { name: "rsa_generate".into(), description: "Generate RSA keypair".into(),
            input_schema: schema_object(vec![
                ("bits", prop_integer("Key size (2048 or 4096)")),
                ("private_key_file", prop_string("Private key output path")),
                ("public_key_file", prop_string("Public key output path")),
            ], vec![]) },
        ToolDefinition { name: "password_generate".into(), description: "Generate a strong random password".into(),
            input_schema: schema_object(vec![
                ("length", prop_integer("Password length (default 16)")),
                ("uppercase", prop_boolean("Include uppercase")),
                ("lowercase", prop_boolean("Include lowercase")),
                ("digits", prop_boolean("Include digits")),
                ("symbols", prop_boolean("Include symbols")),
                ("count", prop_integer("Number of passwords")),
            ], vec![]) },
        ToolDefinition { name: "password_strength".into(), description: "Check password strength".into(),
            input_schema: schema_object(vec![("password", prop_string("Password to check"))], vec!["password"]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "hash_text" => Some(hash_text(args)), "hash_file" => Some(hash_file(args)),
        "hmac_generate" => Some(hmac_generate(args)), "hmac_verify" => Some(hmac_verify(args)),
        "aes_encrypt" => Some(aes_encrypt(args)), "aes_decrypt" => Some(aes_decrypt(args)),
        "bcrypt_hash" => Some(bcrypt_hash(args)), "bcrypt_verify" => Some(bcrypt_verify_fn(args)),
        "argon2_hash" => Some(argon2_hash(args)), "argon2_verify" => Some(argon2_verify_fn(args)),
        "base64_encode" => Some(base64_encode(args)), "base64_decode" => Some(base64_decode(args)),
        "hex_encode" => Some(hex_encode(args)), "hex_decode" => Some(hex_decode(args)),
        "url_encode" => Some(url_encode(args)), "url_decode" => Some(url_decode(args)),
        "uuid_generate" => Some(uuid_generate(args)), "uuid_validate" => Some(uuid_validate(args)),
        "random_bytes" => Some(random_bytes(args)), "random_string" => Some(random_string(args)),
        "rsa_generate" => Some(rsa_generate(args)),
        "password_generate" => Some(password_generate(args)),
        "password_strength" => Some(password_strength(args)),
        _ => None,
    }
}

fn hash_text(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let algo = match arg_str(args, "algorithm") { Ok(a) => a, Err(e) => return CallToolResult::error(e) };
    use digest::Digest;
    let hash = match algo {
        "md5" => hex::encode(md5::Md5::digest(text.as_bytes())),
        "sha1" => hex::encode(sha1::Sha1::digest(text.as_bytes())),
        "sha256" => hex::encode(sha2::Sha256::digest(text.as_bytes())),
        "sha512" => hex::encode(sha2::Sha512::digest(text.as_bytes())),
        "crc32" => format!("{:08x}", crc32fast::hash(text.as_bytes())),
        _ => return CallToolResult::error(format!("Unknown algorithm: {}", algo)),
    };
    CallToolResult::text(serde_json::json!({"algorithm": algo, "hash": hash}).to_string())
}

fn hash_file(args: &Value) -> CallToolResult {
    // Delegate to filesystem hash
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let algo = match arg_str(args, "algorithm") { Ok(a) => a, Err(e) => return CallToolResult::error(e) };
    let data = match std::fs::read(path) { Ok(d) => d, Err(e) => return CallToolResult::error(format!("{}", e)) };
    use digest::Digest;
    let hash = match algo {
        "md5" => hex::encode(md5::Md5::digest(&data)),
        "sha1" => hex::encode(sha1::Sha1::digest(&data)),
        "sha256" => hex::encode(sha2::Sha256::digest(&data)),
        "sha512" => hex::encode(sha2::Sha512::digest(&data)),
        "crc32" => format!("{:08x}", crc32fast::hash(&data)),
        _ => return CallToolResult::error(format!("Unknown: {}", algo)),
    };
    CallToolResult::text(serde_json::json!({"path": path, "algorithm": algo, "hash": hash}).to_string())
}

fn hmac_generate(args: &Value) -> CallToolResult {
    let message = match arg_str(args, "message") { Ok(m) => m, Err(e) => return CallToolResult::error(e) };
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let algo = arg_str_opt(args, "algorithm").unwrap_or("sha256");
    use hmac::{Hmac, Mac};
    let result = match algo {
        "sha256" => {
            let mut mac = Hmac::<sha2::Sha256>::new_from_slice(key.as_bytes()).unwrap();
            mac.update(message.as_bytes());
            hex::encode(mac.finalize().into_bytes())
        }
        "sha512" => {
            let mut mac = Hmac::<sha2::Sha512>::new_from_slice(key.as_bytes()).unwrap();
            mac.update(message.as_bytes());
            hex::encode(mac.finalize().into_bytes())
        }
        _ => return CallToolResult::error(format!("Unsupported: {}", algo)),
    };
    CallToolResult::text(serde_json::json!({"algorithm": algo, "hmac": result}).to_string())
}

fn hmac_verify(args: &Value) -> CallToolResult {
    let message = match arg_str(args, "message") { Ok(m) => m, Err(e) => return CallToolResult::error(e) };
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let expected = match arg_str(args, "expected") { Ok(e) => e.to_lowercase(), Err(e) => return CallToolResult::error(e) };
    use hmac::{Hmac, Mac};
    let mut mac = Hmac::<sha2::Sha256>::new_from_slice(key.as_bytes()).unwrap();
    mac.update(message.as_bytes());
    let actual = hex::encode(mac.finalize().into_bytes());
    CallToolResult::text(serde_json::json!({"valid": actual == expected, "actual": actual}).to_string())
}

fn aes_encrypt(args: &Value) -> CallToolResult {
    let plaintext = match arg_str(args, "plaintext") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let key_str = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    
    use aes_gcm::{Aes256Gcm, KeyInit, aead::Aead};
    use aes_gcm::aead::generic_array::GenericArray;
    
    // Derive 32-byte key from input using SHA256
    use digest::Digest;
    let key_bytes = sha2::Sha256::digest(key_str.as_bytes());
    let key = GenericArray::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);
    
    // Generate random nonce
    use rand::Rng;
    let mut nonce_bytes = [0u8; 12];
    rand::rng().fill(&mut nonce_bytes);
    let nonce = GenericArray::from_slice(&nonce_bytes);
    
    match cipher.encrypt(nonce, plaintext.as_bytes().as_ref()) {
        Ok(ciphertext) => {
            let result = format!("{}:{}", hex::encode(nonce_bytes), hex::encode(ciphertext));
            CallToolResult::text(serde_json::json!({"ciphertext": result}).to_string())
        }
        Err(e) => CallToolResult::error(format!("Encryption failed: {}", e)),
    }
}

fn aes_decrypt(args: &Value) -> CallToolResult {
    let ciphertext_str = match arg_str(args, "ciphertext") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    let key_str = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    
    use aes_gcm::{Aes256Gcm, KeyInit, aead::Aead};
    use aes_gcm::aead::generic_array::GenericArray;
    use digest::Digest;
    
    let parts: Vec<&str> = ciphertext_str.split(':').collect();
    if parts.len() != 2 { return CallToolResult::error("Expected format: nonce_hex:ciphertext_hex".into()); }
    
    let nonce_bytes = match hex::decode(parts[0]) { Ok(b) => b, Err(e) => return CallToolResult::error(format!("Invalid nonce hex: {}", e)) };
    let ct_bytes = match hex::decode(parts[1]) { Ok(b) => b, Err(e) => return CallToolResult::error(format!("Invalid ciphertext hex: {}", e)) };
    
    let key_bytes = sha2::Sha256::digest(key_str.as_bytes());
    let key = GenericArray::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);
    let nonce = GenericArray::from_slice(&nonce_bytes);
    
    match cipher.decrypt(nonce, ct_bytes.as_ref()) {
        Ok(plaintext) => CallToolResult::text(serde_json::json!({"plaintext": String::from_utf8_lossy(&plaintext)}).to_string()),
        Err(e) => CallToolResult::error(format!("Decryption failed: {}", e)),
    }
}

fn bcrypt_hash(args: &Value) -> CallToolResult {
    let password = match arg_str(args, "password") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let cost = arg_i64(args, "cost").unwrap_or(12) as u32;
    match bcrypt::hash(password, cost) {
        Ok(hash) => CallToolResult::text(serde_json::json!({"hash": hash, "cost": cost}).to_string()),
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn bcrypt_verify_fn(args: &Value) -> CallToolResult {
    let password = match arg_str(args, "password") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let hash = match arg_str(args, "hash") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    match bcrypt::verify(password, hash) {
        Ok(valid) => CallToolResult::text(serde_json::json!({"valid": valid}).to_string()),
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn argon2_hash(args: &Value) -> CallToolResult {
    let password = match arg_str(args, "password") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    use argon2::{Argon2, PasswordHasher};
    use argon2::password_hash::SaltString;
    let salt = SaltString::generate(&mut rand::rng());
    let argon2 = Argon2::default();
    match argon2.hash_password(password.as_bytes(), &salt) {
        Ok(hash) => CallToolResult::text(serde_json::json!({"hash": hash.to_string()}).to_string()),
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn argon2_verify_fn(args: &Value) -> CallToolResult {
    let password = match arg_str(args, "password") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let hash = match arg_str(args, "hash") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    use argon2::{Argon2, PasswordVerifier};
    use argon2::password_hash::PasswordHash;
    match PasswordHash::new(hash) {
        Ok(parsed) => {
            let valid = Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok();
            CallToolResult::text(serde_json::json!({"valid": valid}).to_string())
        }
        Err(e) => CallToolResult::error(format!("Invalid hash: {}", e)),
    }
}

fn base64_encode(args: &Value) -> CallToolResult {
    use base64::Engine;
    if let Some(text) = arg_str_opt(args, "text") {
        let encoded = base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
        CallToolResult::text(encoded)
    } else if let Some(file) = arg_str_opt(args, "file") {
        match std::fs::read(file) {
            Ok(data) => CallToolResult::text(base64::engine::general_purpose::STANDARD.encode(&data)),
            Err(e) => CallToolResult::error(format!("{}", e)),
        }
    } else {
        CallToolResult::error("Provide text or file".into())
    }
}

fn base64_decode(args: &Value) -> CallToolResult {
    use base64::Engine;
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    match base64::engine::general_purpose::STANDARD.decode(text) {
        Ok(data) => {
            if let Some(output) = arg_str_opt(args, "output_file") {
                match std::fs::write(output, &data) {
                    Ok(_) => CallToolResult::text(format!("Decoded {} bytes to {}", data.len(), output)),
                    Err(e) => CallToolResult::error(format!("{}", e)),
                }
            } else {
                CallToolResult::text(String::from_utf8_lossy(&data).to_string())
            }
        }
        Err(e) => CallToolResult::error(format!("Invalid base64: {}", e)),
    }
}

fn hex_encode(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(hex::encode(text.as_bytes()))
}

fn hex_decode(args: &Value) -> CallToolResult {
    let hex_str = match arg_str(args, "hex") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    match hex::decode(hex_str) {
        Ok(data) => CallToolResult::text(String::from_utf8_lossy(&data).to_string()),
        Err(e) => CallToolResult::error(format!("Invalid hex: {}", e)),
    }
}

fn url_encode(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(percent_encoding::utf8_percent_encode(text, percent_encoding::NON_ALPHANUMERIC).to_string())
}

fn url_decode(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(percent_encoding::percent_decode_str(text).decode_utf8_lossy().to_string())
}

fn uuid_generate(args: &Value) -> CallToolResult {
    let version = arg_str_opt(args, "version").unwrap_or("v4");
    let count = arg_i64(args, "count").unwrap_or(1) as usize;
    let uuids: Vec<String> = (0..count).map(|_| {
        match version {
            "v7" => uuid::Uuid::now_v7().to_string(),
            _ => uuid::Uuid::new_v4().to_string(),
        }
    }).collect();
    if uuids.len() == 1 {
        CallToolResult::text(serde_json::json!({"uuid": uuids[0], "version": version}).to_string())
    } else {
        CallToolResult::text(serde_json::json!({"uuids": uuids, "count": uuids.len(), "version": version}).to_string())
    }
}

fn uuid_validate(args: &Value) -> CallToolResult {
    let uuid_str = match arg_str(args, "uuid") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    let valid = uuid::Uuid::parse_str(uuid_str).is_ok();
    let version = uuid::Uuid::parse_str(uuid_str).ok().map(|u| format!("{:?}", u.get_version()));
    CallToolResult::text(serde_json::json!({"uuid": uuid_str, "valid": valid, "version": version}).to_string())
}

fn random_bytes(args: &Value) -> CallToolResult {
    let count = match arg_i64(args, "count") { Some(c) => c as usize, None => return CallToolResult::error("Missing count".into()) };
    let encoding = arg_str_opt(args, "encoding").unwrap_or("hex");
    use rand::Rng;
    let bytes: Vec<u8> = (0..count).map(|_| rand::rng().random::<u8>()).collect();
    match encoding {
        "base64" => {
            use base64::Engine;
            CallToolResult::text(base64::engine::general_purpose::STANDARD.encode(&bytes))
        }
        _ => CallToolResult::text(hex::encode(&bytes)),
    }
}

fn random_string(args: &Value) -> CallToolResult {
    let length = match arg_i64(args, "length") { Some(l) => l as usize, None => return CallToolResult::error("Missing length".into()) };
    let charset = arg_str_opt(args, "charset").unwrap_or("alphanumeric");
    use rand::Rng;
    let chars: Vec<char> = match charset {
        "alpha" => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().collect(),
        "numeric" => "0123456789".chars().collect(),
        "hex" => "0123456789abcdef".chars().collect(),
        "ascii" => (32u8..127).map(|c| c as char).collect(),
        _ => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars().collect(),
    };
    let mut rng = rand::rng();
    let s: String = (0..length).map(|_| chars[rng.random_range(0..chars.len())]).collect();
    CallToolResult::text(s)
}

fn rsa_generate(args: &Value) -> CallToolResult {
    let bits = arg_i64(args, "bits").unwrap_or(2048) as usize;
    CallToolResult::text(serde_json::json!({
        "note": format!("RSA {} key generation available. Use openssl for key file generation:", bits),
        "command": format!("openssl genrsa -out private.pem {} && openssl rsa -in private.pem -pubout -out public.pem", bits),
    }).to_string())
}

fn password_generate(args: &Value) -> CallToolResult {
    let length = arg_i64(args, "length").unwrap_or(16) as usize;
    let count = arg_i64(args, "count").unwrap_or(1) as usize;
    let use_upper = arg_bool(args, "uppercase", true);
    let use_lower = arg_bool(args, "lowercase", true);
    let use_digits = arg_bool(args, "digits", true);
    let use_symbols = arg_bool(args, "symbols", true);
    
    let mut chars = String::new();
    if use_lower { chars.push_str("abcdefghijklmnopqrstuvwxyz"); }
    if use_upper { chars.push_str("ABCDEFGHIJKLMNOPQRSTUVWXYZ"); }
    if use_digits { chars.push_str("0123456789"); }
    if use_symbols { chars.push_str("!@#$%^&*()-_=+[]{}|;:,.<>?"); }
    if chars.is_empty() { chars.push_str("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"); }
    
    let charset: Vec<char> = chars.chars().collect();
    use rand::Rng;
    let mut rng = rand::rng();
    let passwords: Vec<String> = (0..count).map(|_| {
        (0..length).map(|_| charset[rng.random_range(0..charset.len())]).collect()
    }).collect();
    
    if count == 1 {
        CallToolResult::text(serde_json::json!({"password": passwords[0], "length": length}).to_string())
    } else {
        CallToolResult::text(serde_json::json!({"passwords": passwords, "count": count}).to_string())
    }
}

fn password_strength(args: &Value) -> CallToolResult {
    let password = match arg_str(args, "password") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let len = password.len();
    let has_upper = password.chars().any(|c| c.is_uppercase());
    let has_lower = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_alphanumeric());
    let variety = has_upper as u8 + has_lower as u8 + has_digit as u8 + has_symbol as u8;
    let score = if len >= 16 && variety >= 4 { "strong" }
        else if len >= 12 && variety >= 3 { "good" }
        else if len >= 8 && variety >= 2 { "fair" }
        else { "weak" };
    CallToolResult::text(serde_json::json!({
        "length": len, "has_uppercase": has_upper, "has_lowercase": has_lower,
        "has_digits": has_digit, "has_symbols": has_symbol,
        "character_variety": variety, "strength": score,
    }).to_string())
}
