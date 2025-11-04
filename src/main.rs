#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod utils;

use anyhow::{Context, Result};
use app::config::{GAIN, INITIAL_CAPACITY, OUTPUT_DEVICE_MATCH, PROJECT_ROOT, QUIT_KEY_VK};
use app::instance::ensure_single_instance;
use app::tray::setup_tray_icon_menu;
use app::types::{Events, State};
use audio::{
    discover_keyfiles, format_audio_name, get_current_recording_mic, load_wav_to_buffer,
    pick_device, vk_from_letter, AudioDeviceManager,
};
use cpal::traits::HostTrait;
use rodio::{DeviceTrait, OutputStream};
use std::collections::HashMap;
use std::mem::MaybeUninit;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use trayicon::TrayIconBuilder;
use windows::core::HSTRING;
use windows::Win32::Foundation::TRUE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_NOREPEAT, MOD_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MessageBoxW, TranslateMessage, MB_ICONERROR, MB_ICONINFORMATION,
    MB_OK, MB_SETFOREGROUND, MB_TOPMOST, WM_HOTKEY,
};

fn main() {
    if let Err(e) = run() {
        let error_msg = HSTRING::from(format!("AltWave failed to start:\n\n{}", e));
        let title = HSTRING::from("AltWave Error");

        unsafe {
            MessageBoxW(
                None,
                &error_msg,
                &title,
                MB_OK | MB_ICONERROR | MB_TOPMOST | MB_SETFOREGROUND,
            );
        }
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let _mutex_handle = ensure_single_instance()?;

    log!(INIT, "AltWave starting up...");

    let (sender, receiver) = std::sync::mpsc::channel::<Events>();

    let mut tray_icon = TrayIconBuilder::new()
        .sender(move |e| sender.send(*e).unwrap())
        .icon_from_buffer(include_bytes!("../res/icon.ico"))
        .tooltip("AltWave")
        .on_click(Events::LeftClickTrayIcon)
        .build()
        .unwrap();

    setup_tray_icon_menu(&mut tray_icon, State::Running)?;

    let cable_device = pick_device(OUTPUT_DEVICE_MATCH)?;
    let cable_name = cable_device
        .name()
        .unwrap_or_else(|_| "<unknown>".to_string());
    log!(FIND, "Output device: {}", cable_name);

    let (cable_stream, cable_handle) =
        OutputStream::try_from_device(&cable_device).context("Creating CABLE output stream")?;

    let host = cpal::default_host();
    let speaker_device_cpal = host
        .default_output_device()
        .context("No default output device found")?;
    let speaker_device = rodio::Device::from(speaker_device_cpal);
    let speaker_name = speaker_device
        .name()
        .unwrap_or_else(|_| "<unknown>".to_string());
    log!(FIND, "Speaker device: {}", speaker_name);

    let cable_device_name = cable_device.name().unwrap_or_default();
    let speaker_device_name = speaker_device.name().unwrap_or_default();
    let is_dual_output = cable_device_name != speaker_device_name;

    log!(
        FIND,
        "Dual output mode: {}",
        if is_dual_output {
            "enabled"
        } else {
            "disabled (same device)"
        }
    );

    let (speaker_handle, speaker_stream) = if is_dual_output {
        let (stream, handle) = OutputStream::try_from_device(&speaker_device)
            .context("Creating Speaker output stream")?;
        (Some(handle), Some(stream))
    } else {
        (None, None)
    };

    let audio_manager = Arc::new(AudioDeviceManager::new(
        cable_handle,
        cable_stream,
        speaker_handle,
        speaker_stream,
        is_dual_output,
    ));

    if let Ok(current_mic) = get_current_recording_mic() {
        log!(FIND, "Current recording mic: {}", current_mic);
    }

    log!(INIT, "Audio manager ready");

    let dir = PathBuf::from(PROJECT_ROOT).join("audio");
    let key_to_path = discover_keyfiles(&dir)?;
    log!(LOAD, "Found {} spell files", key_to_path.len());

    let mut key_to_buf: HashMap<char, (u16, u32, Vec<f32>)> =
        HashMap::with_capacity(INITIAL_CAPACITY);
    let mut key_to_skill: HashMap<char, String> = HashMap::with_capacity(INITIAL_CAPACITY);
    for (k, (path, skill)) in &key_to_path {
        let buf = load_wav_to_buffer(path, GAIN)?;
        key_to_buf.insert(*k, buf);
        key_to_skill.insert(*k, skill.clone());
        log!(LOAD, "Loaded {} -> {}", k, format_audio_name(skill));
    }

    let mut id_to_key: HashMap<i32, char> = HashMap::with_capacity(INITIAL_CAPACITY);
    let mut next_id: i32 = 1;

    ctrlc::set_handler(move || {
        log!(QUIT, "Ctrl+C detected - shutting down...");
        std::process::exit(0);
    })
    .context("Failed to set Ctrl+C handler")?;

    unsafe {
        for (&key, (_, skill)) in &key_to_path {
            let id = next_id;
            next_id += 1;
            let vk = vk_from_letter(key);
            RegisterHotKey(None, id, MOD_ALT | MOD_NOREPEAT, vk)
                .with_context(|| format!("RegisterHotKey failed for ALT+{}", key))?;
            id_to_key.insert(id, key);
            log!(HOTK, "ALT+{} -> {}", key, format_audio_name(skill));
        }
        let quit_id = next_id;
        next_id += 1;
        RegisterHotKey(None, quit_id, MOD_ALT | MOD_NOREPEAT, QUIT_KEY_VK)
            .context("RegisterHotKey failed for ALT+Esc key")?;
        log!(HOTK, "ALT+Esc -> quit");

        let show_list_id = next_id;
        RegisterHotKey(
            None,
            show_list_id,
            MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
            vk_from_letter('S'),
        )
        .context("RegisterHotKey failed for ALT+Shift+S key")?;
        log!(HOTK, "ALT+Shift+S -> show hotkey list");

        struct CleanupGuard {
            ids: Vec<i32>,
        }
        impl Drop for CleanupGuard {
            fn drop(&mut self) {
                unsafe {
                    for id in &self.ids {
                        let _ = UnregisterHotKey(None, *id);
                    }
                }
                log!(QUIT, "App shutting down - hotkeys unregistered");
            }
        }
        let mut all_ids: Vec<i32> = id_to_key.keys().copied().collect();
        all_ids.push(quit_id);
        all_ids.push(show_list_id);
        let _cleanup_guard = CleanupGuard { ids: all_ids };

        log!(
            INIT,
            "Ready. Press ALT+hotkeys to play, ALT+Shift+S for list, ALT+Esc to quit"
        );

        let state = Arc::new(Mutex::new(State::Running));

        let state_for_tray = Arc::clone(&state);
        let _ = std::thread::Builder::new()
            .name("Tray_Thread".to_string())
            .spawn(move || tray_thread(receiver, tray_icon, state_for_tray));

        loop {
            #[allow(unused_unsafe)]
            unsafe {
                let mut msg = MaybeUninit::uninit();
                let bret = GetMessageW(msg.as_mut_ptr(), None, 0, 0);

                if bret == TRUE {
                    let msg = msg.assume_init();
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);

                    if msg.message == WM_HOTKEY {
                        let id = msg.wParam.0 as i32;
                        if id == quit_id {
                            log!(QUIT, "ALT+Esc pressed - shutting down...");
                            break;
                        } else if id == show_list_id {
                            let mut lines: Vec<String> = vec!["Registered Hotkeys:\n".to_string()];
                            let mut sorted_keys: Vec<(char, String)> = key_to_skill
                                .iter()
                                .map(|(&k, skill)| (k, format_audio_name(skill)))
                                .collect();
                            sorted_keys.sort_by_key(|(k, _)| *k);

                            for (key, skill_name) in sorted_keys {
                                lines.push(format!("ALT+{} -> {}", key, skill_name));
                            }
                            lines.push("\nALT+Esc -> Quit".to_string());
                            lines.push("ALT+Shift+S -> Show this list".to_string());

                            let message = lines.join("\n");
                            let msg_hstring = HSTRING::from(message);
                            let title = HSTRING::from("AltWave - Hotkey List");

                            unsafe {
                                MessageBoxW(
                                    None,
                                    &msg_hstring,
                                    &title,
                                    MB_OK | MB_ICONINFORMATION | MB_TOPMOST | MB_SETFOREGROUND,
                                );
                            }
                            log!(HOTK, "Hotkey list displayed");
                        } else if let Some(&key) = id_to_key.get(&id) {
                            let state_guard = state.lock().unwrap();
                            if *state_guard == State::Running {
                                drop(state_guard);
                                if let Some((channels, sample_rate, samples)) = key_to_buf.get(&key)
                                {
                                    let skill_name = key_to_skill.get(&key).cloned();
                                    audio_manager.play_audio(
                                        *channels,
                                        *sample_rate,
                                        samples,
                                        skill_name,
                                        key,
                                    );
                                }
                            } else {
                                log!(SWTC, "Hotkey ignored (ALT+{}) - app is paused", key);
                            }
                        }
                    }
                } else {
                    break;
                }
            }
        }
    }

    Ok(())
}

fn tray_thread(
    receiver: std::sync::mpsc::Receiver<Events>,
    mut tray_icon: trayicon::TrayIcon<Events>,
    state: Arc<Mutex<State>>,
) {
    receiver.iter().for_each(|m| match m {
        Events::LeftClickTrayIcon => {
            tray_icon.show_menu().unwrap();
        }
        Events::TogglePauseResume => {
            let mut state_guard = state.lock().unwrap();
            *state_guard = match *state_guard {
                State::Running => {
                    log!(SWTC, "Paused - all shortcuts frozen");
                    State::Paused
                }
                State::Paused => {
                    log!(SWTC, "Resumed - all shortcuts active");
                    State::Running
                }
            };
            let state_val = *state_guard;
            drop(state_guard);
            let _ = setup_tray_icon_menu(&mut tray_icon, state_val);
        }
        Events::Quit => std::process::exit(0),
    });
}
