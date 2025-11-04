use super::config::MUTEX_NAME;
use anyhow::{bail, Result};
use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, GetLastError, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;

/// Check if another instance is already running
pub fn ensure_single_instance() -> Result<HANDLE> {
    let mutex_name = HSTRING::from(MUTEX_NAME);

    unsafe {
        let handle = CreateMutexW(
            None,
            windows::Win32::Foundation::BOOL::from(true),
            &mutex_name,
        );

        if handle.is_err() {
            bail!("Failed to create mutex");
        }

        let handle = handle.unwrap();

        let last_error = GetLastError();
        if last_error == windows::Win32::Foundation::ERROR_ALREADY_EXISTS {
            CloseHandle(handle)?;
            bail!("Another instance of AltWave is already running!");
        }

        Ok(handle)
    }
}

