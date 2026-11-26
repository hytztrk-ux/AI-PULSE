use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use keyring::Entry;
use zeroize::Zeroizing;

use crate::core::error::{AppError, AppResult};

const SERVICE_NAME: &str = "com.aipulse.desktop";

#[derive(Clone, Default)]
pub struct CredentialStore;

impl CredentialStore {
    pub fn new() -> Self {
        Self
    }

    /// Stores a secret string in Windows Credential Manager under `credential_ref`.
    pub fn store_secret(&self, credential_ref: &str, secret: &str) -> AppResult<()> {
        if credential_ref.trim().is_empty() {
            return Err(AppError::Validation("Empty credential reference".into()));
        }
        let secret_clean = Zeroizing::new(secret.trim().to_string());
        if secret_clean.is_empty() {
            return Err(AppError::Validation("Secret cannot be empty".into()));
        }
        let entry = Entry::new(SERVICE_NAME, credential_ref)
            .map_err(|e| AppError::Security(e.to_string()))?;
        entry
            .set_password(&secret_clean)
            .map_err(|e| AppError::Security(e.to_string()))
    }

    /// Reads a secret from Windows Credential Manager into a zeroizing buffer.
    pub fn read_secret(&self, credential_ref: &str) -> AppResult<Option<Zeroizing<String>>> {
        let entry = Entry::new(SERVICE_NAME, credential_ref)
            .map_err(|e| AppError::Security(e.to_string()))?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(Zeroizing::new(secret))),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(AppError::Security(e.to_string())),
        }
    }

    /// Securely deletes a credential when an account is removed or rotated.
    pub fn delete_secret(&self, credential_ref: &str) -> AppResult<()> {
        let entry = Entry::new(SERVICE_NAME, credential_ref)
            .map_err(|e| AppError::Security(e.to_string()))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(AppError::Security(e.to_string())),
        }
    }
}

/// Encrypts sensitive local bytes with Windows DPAPI (CurrentUser scope) and encodes as Base64.
pub fn dpapi_protect(plaintext: &[u8]) -> AppResult<String> {
    #[cfg(target_os = "windows")]
    {
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Cryptography::{
            CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        };

        let mut in_blob = CRYPT_INTEGER_BLOB {
            cbData: plaintext.len() as u32,
            pbData: plaintext.as_ptr() as *mut u8,
        };
        let mut out_blob = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: null_mut(),
        };

        let ok = unsafe {
            CryptProtectData(
                &mut in_blob,
                null(),
                null(),
                null_mut(),
                null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };

        if ok == 0 {
            return Err(AppError::Security(format!(
                "DPAPI CryptProtectData failed: {}",
                std::io::Error::last_os_error()
            )));
        }

        let encrypted = unsafe {
            let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
            let vec = slice.to_vec();
            LocalFree(out_blob.pbData as _);
            vec
        };

        Ok(B64.encode(encrypted))
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = plaintext;
        Err(AppError::Security("DPAPI is only supported on Windows".into()))
    }
}

/// Decrypts a Base64-encoded DPAPI blob back into a zeroizing byte vector.
pub fn dpapi_unprotect(encoded: &str) -> AppResult<Zeroizing<Vec<u8>>> {
    #[cfg(target_os = "windows")]
    {
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Cryptography::{
            CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        };

        let mut encrypted = B64
            .decode(encoded.trim())
            .map_err(|e| AppError::Security(format!("Invalid DPAPI payload: {e}")))?;

        let mut in_blob = CRYPT_INTEGER_BLOB {
            cbData: encrypted.len() as u32,
            pbData: encrypted.as_mut_ptr(),
        };
        let mut out_blob = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: null_mut(),
        };

        let ok = unsafe {
            CryptUnprotectData(
                &mut in_blob,
                null_mut(),
                null(),
                null_mut(),
                null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };

        if ok == 0 {
            return Err(AppError::Security(format!(
                "DPAPI CryptUnprotectData failed: {}",
                std::io::Error::last_os_error()
            )));
        }

        let decrypted = unsafe {
            let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
            let mut vec = Zeroizing::new(slice.to_vec());
            // Zero unmanaged buffer before freeing
            std::ptr::write_bytes(out_blob.pbData, 0, out_blob.cbData as usize);
            LocalFree(out_blob.pbData as _);
            let _ = &mut vec;
            vec
        };

        Ok(decrypted)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = encoded;
        Err(AppError::Security("DPAPI is only supported on Windows".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::{dpapi_protect, dpapi_unprotect};

    #[test]
    fn dpapi_round_trip() {
        let secret = b"sk-test-ai-pulse-dpapi-roundtrip-9911";
        let protected = dpapi_protect(secret).expect("DPAPI protect should succeed on Windows");
        assert_ne!(protected.as_bytes(), secret);
        let recovered = dpapi_unprotect(&protected).expect("DPAPI unprotect should succeed");
        assert_eq!(recovered.as_slice(), secret);
    }
}
