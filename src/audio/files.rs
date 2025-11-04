use anyhow::{bail, Context, Result};
use rodio::{Decoder, Source};
use std::collections::HashMap;
use std::fs;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

/// Discover files like "q.fireball.wav" and map 'Q' -> (path, skillname)
pub fn discover_keyfiles(dir: &Path) -> Result<HashMap<char, (PathBuf, String)>> {
    let mut map = HashMap::new();
    for entry in fs::read_dir(dir).with_context(|| format!("Reading {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let ext_ok = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("wav"))
            .unwrap_or(false);
        if !ext_ok {
            continue;
        }

        let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let name_without_ext = fname.trim_end_matches(".wav").trim_end_matches(".WAV");

        if let Some(dot_pos) = name_without_ext.find('.') {
            let letter_part = &name_without_ext[..dot_pos];
            let skill_part = &name_without_ext[dot_pos + 1..];

            if let Some(c) = letter_part.chars().next() {
                if c.is_ascii_alphabetic() && letter_part.len() == 1 {
                    let key = c.to_ascii_uppercase();
                    if map.contains_key(&key) {
                        bail!(
                            "Duplicate first-letter hotkey '{}' in folder (you said no duplicates).",
                            key
                        );
                    }
                    map.insert(key, (path.clone(), skill_part.to_string()));
                } else {
                    crate::log!(WARN, "Skipping '{}' (invalid letter format)", fname);
                }
            }
        } else {
            crate::log!(WARN, "Skipping '{}' (no dot separator found)", fname);
        }
    }
    if map.is_empty() {
        bail!(
            "No WAV files with letter.audio_name format found in {}",
            dir.display()
        );
    }
    Ok(map)
}

#[inline]
pub fn load_wav_to_buffer(path: &Path, gain: f32) -> Result<(u16, u32, Vec<f32>)> {
    let file = File::open(path).with_context(|| format!("Opening {}", path.display()))?;
    let decoder = Decoder::new(BufReader::new(file))
        .with_context(|| format!("Decoding {}", path.display()))?;

    let sample_rate = decoder.sample_rate();
    let channels = decoder.channels();
    let samples: Vec<f32> = decoder.convert_samples::<f32>().collect();

    let gained: Vec<f32> = if (gain - 1.0).abs() < f32::EPSILON {
        samples
    } else {
        samples.into_iter().map(|s| s * gain).collect()
    };

    Ok((channels, sample_rate, gained))
}

/// Format audio name: replace underscores with spaces and capitalize words
/// "audio_name" -> "Audio Name"
pub fn format_audio_name(audio_name: &str) -> String {
    audio_name
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A..Z -> 0x41..0x5A  
#[inline(always)]
pub const fn vk_from_letter(letter: char) -> u32 {
    (letter as u8).to_ascii_uppercase() as u32
}

