use super::files::format_audio_name;
use anyhow::bail;
use anyhow::Result;
use cpal::traits::HostTrait;
use rodio::buffer::SamplesBuffer;
use rodio::{cpal, DeviceTrait, Sink};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::thread;
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DETACHED_PROCESS: u32 = 0x0000_0008;

pub struct AudioDeviceManager {
    cable_handle: rodio::OutputStreamHandle,
    speaker_handle: Option<rodio::OutputStreamHandle>,
    _cable_stream: rodio::OutputStream,
    _speaker_stream: Option<rodio::OutputStream>,
    is_dual_output: bool,
}

impl AudioDeviceManager {
    pub fn new(
        cable_handle: rodio::OutputStreamHandle,
        cable_stream: rodio::OutputStream,
        speaker_handle: Option<rodio::OutputStreamHandle>,
        speaker_stream: Option<rodio::OutputStream>,
        is_dual: bool,
    ) -> Self {
        crate::log!(INIT, "Audio manager initialized - dual output: {}", is_dual);

        AudioDeviceManager {
            cable_handle,
            speaker_handle,
            _cable_stream: cable_stream,
            _speaker_stream: speaker_stream,
            is_dual_output: is_dual,
        }
    }

    #[inline(always)]
    pub fn play_audio(
        &self,
        channels: u16,
        sample_rate: u32,
        samples: &[f32],
        skill_name: Option<String>,
        key: char,
    ) {
        let should_hold_v = skill_name
            .as_ref()
            .map(|s| s.to_lowercase().starts_with("valorant"))
            .unwrap_or(false);

        if should_hold_v {
            unsafe {
                hold_v_key();
            }
        }

        if let Some(skill) = &skill_name {
            crate::log!(PLAY, "{} (ALT+{})", format_audio_name(skill), key);
        }

        let audio_duration = if should_hold_v {
            let total_samples = samples.len();
            let samples_per_channel = total_samples / channels as usize;
            let duration_secs = samples_per_channel as f64 / sample_rate as f64;
            Some(Duration::from_secs_f64(duration_secs))
        } else {
            None
        };

        let samples_vec = samples.to_vec();

        if let Ok(cable_sink) = Sink::try_new(&self.cable_handle) {
            let cable_buffer = SamplesBuffer::new(channels, sample_rate, samples_vec.clone());
            cable_sink.append(cable_buffer);
            cable_sink.detach();
        }

        if self.is_dual_output {
            if let Some(ref speaker_handle) = self.speaker_handle {
                if let Ok(speaker_sink) = Sink::try_new(speaker_handle) {
                    let speaker_buffer = SamplesBuffer::new(channels, sample_rate, samples_vec);
                    speaker_sink.append(speaker_buffer);
                    speaker_sink.detach();
                }
            }
        }

        if let Some(duration) = audio_duration {
            thread::spawn(move || {
                thread::sleep(duration);
                unsafe {
                    release_v_key();
                }
            });
        }
    }
}

#[inline]
pub fn pick_device(substring: &str) -> Result<rodio::Device> {
    let host = cpal::default_host();
    let needle = substring.to_lowercase();

    if let Ok(devices) = host.output_devices() {
        for dev in devices {
            let name = dev.name().unwrap_or_default();
            if name.to_lowercase().contains(&needle) {
                return Ok(dev);
            }
        }
    }
    if let Some(dev) = host.default_output_device() {
        crate::log!(
            WARN,
            "Device '{}' not found, using default: {}",
            needle,
            dev.name().unwrap_or_default()
        );
        Ok(dev)
    } else {
        bail!("No suitable output device found.");
    }
}

pub fn get_current_recording_mic() -> Result<String> {
    let output = Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
        .args(["-Command", "Get-AudioDevice -Recording | Where-Object Default -eq $true | Select-Object -ExpandProperty Name"])
        .output()?;

    if output.status.success() {
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !name.is_empty() {
            return Ok(name);
        }
    }
    Ok("Unknown Microphone".to_string())
}

/// Hold the V key down using Windows SendInput API
unsafe fn hold_v_key() {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, VIRTUAL_KEY,
    };

    const VK_V: VIRTUAL_KEY = VIRTUAL_KEY(0x56);

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_V,
                wScan: 0,
                dwFlags: KEYBD_EVENT_FLAGS(0),
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let _ = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    crate::log!(PLAY, "V key held down (Valorant audio detected)");
}

/// Release the V key using Windows SendInput API
unsafe fn release_v_key() {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
        VIRTUAL_KEY,
    };

    const VK_V: VIRTUAL_KEY = VIRTUAL_KEY(0x56);

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_V,
                wScan: 0,
                dwFlags: KEYBD_EVENT_FLAGS(KEYEVENTF_KEYUP.0),
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let _ = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    crate::log!(PLAY, "V key released (audio playback complete)");
}
