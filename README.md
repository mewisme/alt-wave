# AltWave

A high-performance Windows application written in Rust that plays sound effects through hotkeys. Perfect for gaming, streaming, or virtual audio routing scenarios.

## Features

- ⚡ **Ultra-fast audio playback** - Pre-loaded audio buffers for instant response
- 🎹 **Global hotkey support** - Press ALT+[key] from anywhere in Windows
- 📋 **Hotkey list** - Press ALT+SHIFT+S to view all registered hotkeys
- 🔊 **Dual audio output** - Play to virtual cable (for recording/streaming) and speakers simultaneously
- 🎨 **Colored logging** - Beautiful, timestamped logs with color-coded event types
- 📁 **Auto-discovery** - Automatically finds and loads audio files from the `audio/` directory
- 🛡️ **Error handling** - Graceful error handling with clear messages
- 🎮 **System tray integration** - Right-click tray icon to pause/resume or quit
- ⏸️ **Pause/Resume** - Temporarily disable hotkeys without quitting the application
- 🔒 **Single instance** - Prevents multiple instances from running simultaneously
- 🎯 **Valorant integration** - Automatically holds V key during Valorant audio playback for in-game voice chat

## Requirements

- **Windows 10/11** (uses Windows APIs for hotkey registration)
- **VB-Audio Cable** - Must be installed ([Download here](https://vb-audio.com/Cable/))
- **Rust toolchain** (for building from source)

## Installation

### Build from Source

```bash
# Clone the repository
git clone https://github.com/mewisme/alt-wave.git
cd alt-wave

# Build in release mode (optimized)
cargo build --release

# The executable will be in target/release/AltWave.exe
```

## Configuration

Edit the constants in `src/app/config.rs` to customize behavior:

```rust
pub const OUTPUT_DEVICE_MATCH: &str = "CABLE Input"; // Virtual audio device name
pub const GAIN: f32 = 1.0; // Audio gain (1.0 = unity, adjust for volume control)
pub const QUIT_KEY_VK: u32 = 0x1B; // VK_ESCAPE - Change to modify quit hotkey
```

## Usage

### 1. Prepare Your Audio Files

Create an `audio/` directory in the project root and add your `.wav` audio files with the following naming convention:

```
{letter}.{audio_name}.wav
```

**Examples:**
- `q.fireball.wav` → ALT+Q plays "Fireball"
- `w.freeze_spell.wav` → ALT+W plays "Freeze Spell"
- `e.magic_missile.wav` → ALT+E plays "Magic Missile"

**Naming Rules:**
- First character must be a single letter (A-Z)
- Followed by a dot (`.`)
- Then the audio name (can contain underscores)
- File extension must be `.wav` (case-insensitive)
- Underscores in audio names will be displayed as spaces in logs (e.g., `fire_ball` → "Fire Ball")

### 2. Run the Application

```bash
cargo run --release
```

Or run the compiled executable directly:
```bash
./target/release/AltWave.exe
```

### 3. Use Hotkeys

- **ALT+[Letter]**: Play the corresponding sound effect
- **ALT+SHIFT+S**: Show list of all registered hotkeys
- **ALT+Esc**: Quit the application
- **Ctrl+C**: Graceful shutdown (unregisters hotkeys)

### 4. System Tray Controls

- **Left-click tray icon**: Open context menu
- **Right-click tray icon**: Open context menu
- **Pause/Resume**: Toggle hotkey functionality (hotkeys are ignored when paused)
- **Quit**: Exit the application

## How It Works

1. **Startup**: 
   - Enforces single instance via Windows mutex
   - Creates system tray icon with context menu
   - Scans for audio devices:
     - Primary: "CABLE Input" (VB-Audio Cable) for recording/streaming
     - Secondary: Default Windows audio output (speakers/headphones)
     - Enables dual output if devices are different

2. **File Discovery**: Scans the `audio/` directory for `.wav` files matching the naming pattern

3. **Pre-loading**: All audio files are loaded into memory at startup for instant playback

4. **Hotkey Registration**: Registers Windows global hotkeys for each discovered audio file

5. **Message Loop**: 
   - Waits for hotkey presses and plays corresponding sounds
   - Handles system tray menu events (pause/resume/quit)
   - For Valorant audio files (names starting with "valorant"), automatically holds V key during playback

6. **Cleanup**: Properly unregisters all hotkeys on exit

## Audio Output Behavior

- **Single Output Mode**: If "CABLE Input" is your default audio device, audio only plays to that device
- **Dual Output Mode**: If "CABLE Input" differs from your default output, audio plays to both:
  - Virtual cable (for OBS/streaming software)
  - Speakers/headphones (so you can hear it)

## Logging

The application uses color-coded, timestamped logging:

- **INIT** (cyan): Initialization messages
- **FIND** (blue): Device discovery
- **LOAD** (green): File loading
- **HOTK** (yellow): Hotkey registration
- **PLAY** (magenta): Audio playback
- **SWTC** (red): State switching (pause/resume)
- **WARN** (yellow): Warnings
- **ERRO** (red): Errors
- **QUIT** (cyan): Shutdown messages

## Example Output

```
[14:23:45.123] INIT AltWave starting up...
[14:23:45.124] FIND Output device: CABLE Input (VB-Audio Virtual Cable)
[14:23:45.125] FIND Speaker device: Speakers (Realtek Audio)
[14:23:45.126] FIND Dual output mode: enabled
[14:23:45.127] FIND Current recording mic: Microphone (Realtek Audio)
[14:23:45.128] INIT Audio manager ready
[14:23:45.129] LOAD Found 9 spell files
[14:23:45.130] LOAD Loaded Q -> Fireball
[14:23:45.131] LOAD Loaded W -> Freeze Spell
[14:23:45.132] HOTK ALT+Q -> Fireball
[14:23:45.133] HOTK ALT+W -> Freeze Spell
[14:23:45.134] HOTK ALT+Esc -> quit
[14:23:45.135] HOTK ALT+Shift+S -> show hotkey list
[14:23:45.136] INIT Ready. Press ALT+hotkeys to play, ALT+Shift+S for list, ALT+Esc to quit
[14:23:50.456] PLAY Fireball (ALT+Q)
[14:23:51.789] PLAY Valorant Sova Ult Enemy (ALT+A)
[14:23:51.790] PLAY V key held down (Valorant audio detected)
[14:23:52.123] PLAY V key released (audio playback complete)
```

## Valorant Integration

For audio files with names starting with "valorant" (case-insensitive), AltWave automatically:
- Holds down the V key (push-to-talk) when playback starts
- Releases the V key when playback completes
- This allows Valorant sound effects to play through in-game voice chat

Example file naming:
- `a.valorant_sova_ult_enemy.wav` → ALT+A will hold V key during playback
- `q.valorant_spike_defusing.wav` → ALT+Q will hold V key during playback

## Troubleshooting

### "Device 'CABLE Input' not found"
- **VB-Audio Cable is required** - Install [VB-Audio Cable](https://vb-audio.com/Cable/)
- Or change `OUTPUT_DEVICE_MATCH` in `src/app/config.rs` to match your virtual audio device name
- The application will fall back to the default Windows audio device if the specified device is not found

### "Another instance of AltWave is already running!"
- Only one instance can run at a time
- Close the existing instance from the system tray or Task Manager before starting a new one

### "No WAV files with letter.audio_name format found"
- Ensure files are in the `audio/` directory
- Check file naming format: `{letter}.{audio_name}.wav`
- Verify files have `.wav` extension

### Hotkeys not working
- Ensure no other application is using the same hotkeys
- Run as administrator if needed (Windows may restrict global hotkeys)

### Audio not playing
- Check Windows audio settings
- Verify virtual cable is properly configured
- Adjust `GAIN` constant if audio is too quiet/loud

## Building for Release

The project is configured for optimal performance in release mode:

```toml
[profile.release]
opt-level = 3          # Maximum optimization
lto = true            # Link-time optimization
codegen-units = 1     # Better optimization
panic = "abort"       # Smaller binary
strip = true          # Strip symbols
```

## Dependencies

- `anyhow` - Error handling
- `rodio` - Audio playback
- `cpal` - Cross-platform audio
- `colored` - Colored terminal output
- `ctrlc` - Ctrl+C handler
- `trayicon` - System tray icon support
- `windows` - Windows API bindings

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Author

**Mew**

- GitHub: [@mewisme](https://github.com/mewisme)

