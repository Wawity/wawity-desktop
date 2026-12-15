#[cfg(windows)]
pub fn protect(value: &str) -> Result<String, String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    use std::slice;
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};

    let input = CRYPT_INTEGER_BLOB {
        cbData: value.len() as u32,
        pbData: value.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(&input, None, None, None, None, 0, &mut output)
            .map_err(|e| format!("DPAPI protect failed: {}", e))?;
        let bytes = slice::from_raw_parts(output.pbData, output.cbData as usize);
        let encoded = STANDARD.encode(bytes);
        let _ = LocalFree(HLOCAL(output.pbData as *mut _));
        Ok(format!("dpapi:{}", encoded))
    }
}

#[cfg(not(windows))]
pub fn protect(_value: &str) -> Result<String, String> {
    Err("DPAPI is only available on Windows".into())
}

#[cfg(windows)]
pub fn unprotect(value: &str) -> Result<String, String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    use std::slice;
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};

    let encoded = value
        .strip_prefix("dpapi:")
        .ok_or_else(|| "protected value has an invalid prefix".to_string())?;
    let encrypted = STANDARD
        .decode(encoded)
        .map_err(|e| format!("DPAPI value is not valid base64: {}", e))?;
    let input = CRYPT_INTEGER_BLOB {
        cbData: encrypted.len() as u32,
        pbData: encrypted.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(&input, None, None, None, None, 0, &mut output)
            .map_err(|e| format!("DPAPI unprotect failed: {}", e))?;
        let bytes = slice::from_raw_parts(output.pbData, output.cbData as usize);
        let plain = String::from_utf8(bytes.to_vec())
            .map_err(|e| format!("DPAPI plaintext is not UTF-8: {}", e))?;
        let _ = LocalFree(HLOCAL(output.pbData as *mut _));
        Ok(plain)
    }
}

#[cfg(not(windows))]
pub fn unprotect(_value: &str) -> Result<String, String> {
    Err("DPAPI is only available on Windows".into())
}

#[cfg(all(test, windows))]
mod tests {
    use super::{protect, unprotect};

    #[test]
    fn dpapi_roundtrip() {
        let original = "vless://uuid@example.invalid:443?security=tls#secret";
        let protected = protect(original).expect("DPAPI protect");
        assert!(protected.starts_with("dpapi:"));
        assert_ne!(protected, original);
        assert_eq!(unprotect(&protected).expect("DPAPI unprotect"), original);
    }
}
