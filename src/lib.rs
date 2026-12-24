//! Creating a Machine ID hash for MacOS/Windows/Linux/iOS.
//!
//! ```
//! let machine_id = mid::get("mySecretKey").unwrap();
//! ```

#[cfg(not(any(
    target_os = "macos",
    target_os = "windows",
    target_os = "linux",
    target_os = "ios"
)))]
compile_error!("Unsupported target OS");

mod errors;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod utils;
#[cfg(target_os = "windows")]
mod windows;

pub use errors::MIDError;
#[cfg(not(target_os = "ios"))]
use hmac_sha256::HMAC;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(target_os = "ios")]
use ios::get_mid_result;
#[cfg(target_os = "linux")]
use linux::get_mid_result;
#[cfg(target_os = "macos")]
use macos::{get_additional_data, get_mid_result};
#[cfg(target_os = "windows")]
use windows::get_mid_result;

#[derive(Debug, PartialEq, Eq, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MidData {
    pub key: String,
    pub result: Vec<String>,
    pub hash: String,
}

#[derive(Debug, PartialEq, Eq, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg(target_os = "macos")]
pub struct AdditionalData {
    pub username: String,
    pub hostname: String,
    pub model_name: String,
    pub os_name: String,
    pub os_version: String,
    pub os_full: String,
    pub chip: String,
    pub chip_short: String,
    pub memsize: u8,
    pub cpu_core_count: u8,
    pub languages: Vec<String>,
}

/// Gets unique platform metrics and returns a `Result`, which can be a MID hash (SHA-256) or a `MIDError`.
///
/// # Errors
///
/// Returns [`Err`] if an error occurred while creating the MachineID.
///
/// # Example
///
/// ```
/// fn get_machine_id() -> Result<String, String> {
///   match mid::get("mySecretKey") {
///       Ok(mid) => Ok(mid),
///       Err(err) => {
///           println!("MID error: {}", err.to_string());
///           Err(err.to_string())
///       }
///   }
/// }
/// ```
pub fn get(key: &str) -> Result<String, MIDError> {
    if key.is_empty() {
        return Err(MIDError::EmptyMidKey);
    }

    #[cfg(target_os = "ios")]
    {
        get_mid_result(key)
    }

    #[cfg(not(target_os = "ios"))]
    {
        let mid = get_mid_result()?;
        let hmac_result = HMAC::mac(mid.as_bytes(), key.as_bytes());
        Ok(hex::encode(hmac_result))
    }
}

/// Returns MID key/result/hash as [`MidData`]
///
/// # Errors
///
/// Returns [`Err`] if an error occurred while creating the MachineID.
///
/// # Example
///
/// ```
/// let mid_data = mid::data("mySecretKey").unwrap();
/// ```
pub fn data(key: &str) -> Result<MidData, MIDError> {
    if key.is_empty() {
        return Err(MIDError::EmptyMidKey);
    }

    #[cfg(target_os = "ios")]
    {
        let hash = get_mid_result(key)?;
        Ok(MidData {
            key: String::from(key),
            result: vec![],
            hash,
        })
    }

    #[cfg(not(target_os = "ios"))]
    {
        let mid = get_mid_result()?;
        let mid_result: Vec<String> = mid.split('|').map(str::to_string).collect();
        let hmac_result = HMAC::mac(mid.as_bytes(), key.as_bytes());
        let mid_hash = hex::encode(hmac_result);

        Ok(MidData {
            key: String::from(key),
            result: mid_result,
            hash: mid_hash,
        })
    }
}

/// Returns additional device data that is not involved in generating the device hash as [`AdditionalData`]
///
/// # Errors
///
/// Returns [`Err`] if an error occurred while retrieving additional data.
///
/// # Example
///
/// ```
/// let additional_data = mid::additional_data().unwrap();
/// println!("Username: {}", additional_data.username);
/// println!("Hostname: {}", additional_data.hostname);
/// println!("Model Name: {}", additional_data.model_name);
/// println!("OS Name: {}", additional_data.os_name);
/// println!("OS Version: {}", additional_data.os_version);
/// println!("OS Full: {}", additional_data.os_full);
/// println!("Chip: {}", additional_data.chip);
/// println!("Chip Short: {}", additional_data.chip_short);
/// println!("Memory Size: {}", additional_data.memsize);
/// println!("CPU Core Count: {}", additional_data.cpu_core_count);
/// println!("Languages: {:?}", additional_data.languages);
/// ```
#[cfg(target_os = "macos")]
pub fn additional_data() -> Result<AdditionalData, MIDError> {
    get_additional_data()
}

/// Output the MID key/result/hash to the console.
///
/// `MID key` - The secret key for hashing
///
/// `MID result` - Array of OS parameters
///
/// `MID hash` - SHA-256 hash from result
///
/// # Example
///
/// ```
/// mid::print("mySecretKey");
/// ```
pub fn print(key: &str) {
    match data(key) {
        Ok(mid) => {
            println!("MID.print[key]: {}", mid.key);
            println!("MID.print[result]: {:?}", mid.result);
            println!("MID.print[hash]: {}", mid.hash);
        }
        Err(err) => println!("MID.print[error]: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_key_returns_error() {
        assert!(matches!(get(""), Err(MIDError::EmptyMidKey)));
        assert!(matches!(data(""), Err(MIDError::EmptyMidKey)));
    }

    #[test]
    fn test_mid_operations() {
        let hash = get("mykey").expect("mid::get should succeed");
        assert_eq!(hash.len(), 64);
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));

        let mid_data = data("mykey").expect("mid::data should succeed");
        assert_eq!(mid_data.key, "mykey");
        assert_eq!(mid_data.hash, hash);
        #[cfg(not(target_os = "ios"))]
        assert!(!mid_data.result.is_empty());

        let other_hash = get("otherkey").expect("mid::get with another key should succeed");
        assert_ne!(hash, other_hash);

        #[cfg(target_os = "macos")]
        {
            let extra = additional_data().expect("mid::additional_data should succeed");
            assert!(!extra.username.is_empty());
            assert!(!extra.hostname.is_empty());
            assert!(!extra.os_version.is_empty());
            assert!(extra.cpu_core_count > 0);
        }

        print("mykey");
    }
}

#[cfg(target_os = "ios")]
pub mod ffi {
    use super::get;
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;

    #[unsafe(no_mangle)]
    pub extern "C" fn mid_get(key: *const c_char) -> *mut c_char {
        if key.is_null() {
            return std::ptr::null_mut();
        }

        let c_str = unsafe { CStr::from_ptr(key) };
        let key_str = match c_str.to_str() {
            Ok(s) => s,
            Err(_) => return std::ptr::null_mut(),
        };

        match get(key_str) {
            Ok(mid) => match CString::new(mid) {
                Ok(c_res) => c_res.into_raw(),
                Err(_) => std::ptr::null_mut(),
            },
            Err(_) => std::ptr::null_mut(),
        }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn mid_free_string(s: *mut c_char) {
        if s.is_null() {
            return;
        }
        unsafe {
            let _ = CString::from_raw(s);
        }
    }
}
