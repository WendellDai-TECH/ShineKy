// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! Machine-bound secret storage via Windows DPAPI (`CryptProtectData`).
//!
//! Used for secrets that live in this user's profile (WebDAV password), where
//! the threat model is "someone reads the config file", not "the user moves to
//! another PC". Backup files themselves never use DPAPI (see backup.rs).

use base64::Engine;

#[cfg(windows)]
pub fn protect(plain: &str) -> Result<String, String> {
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};
    let bytes = plain.as_bytes();
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    let ok = unsafe {
        CryptProtectData(
            &input,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            &mut output,
        )
    };
    if ok == 0 {
        return Err("DPAPI 加密失败".into());
    }
    let vec = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe { windows_sys::Win32::Foundation::LocalFree(output.pbData as *mut _) };
    Ok(base64::engine::general_purpose::STANDARD.encode(vec))
}

#[cfg(windows)]
pub fn unprotect(encoded: &str) -> Result<String, String> {
    use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| "DPAPI 数据格式无效".to_string())?;
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    let ok = unsafe {
        CryptUnprotectData(
            &input,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            &mut output,
        )
    };
    if ok == 0 {
        return Err("DPAPI 解密失败（可能不是本机/本用户加密的数据）".into());
    }
    let vec = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe { windows_sys::Win32::Foundation::LocalFree(output.pbData as *mut _) };
    String::from_utf8(vec).map_err(|_| "DPAPI 解密结果不是 UTF-8".into())
}

#[cfg(not(windows))]
pub fn protect(_plain: &str) -> Result<String, String> {
    Err("DPAPI 仅支持 Windows".into())
}
#[cfg(not(windows))]
pub fn unprotect(_encoded: &str) -> Result<String, String> {
    Err("DPAPI 仅支持 Windows".into())
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn roundtrips_and_binds_to_user() {
        let enc = super::protect("hunter2 网盘密码").unwrap();
        assert_ne!(enc, "hunter2 网盘密码");
        assert_eq!(super::unprotect(&enc).unwrap(), "hunter2 网盘密码");
        assert!(super::unprotect("bm90IGRwYXBp").is_err());
    }
}
