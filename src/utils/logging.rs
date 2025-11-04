use colored::*;
use std::time::SystemTime;

#[macro_export]
macro_rules! log {
    (INIT, $($arg:tt)*) => { $crate::utils::logging::log_msg("INIT", "cyan", format!($($arg)*)); };
    (FIND, $($arg:tt)*) => { $crate::utils::logging::log_msg("FIND", "blue", format!($($arg)*)); };
    (LOAD, $($arg:tt)*) => { $crate::utils::logging::log_msg("LOAD", "green", format!($($arg)*)); };
    (HOTK, $($arg:tt)*) => { $crate::utils::logging::log_msg("HOTK", "yellow", format!($($arg)*)); };
    (PLAY, $($arg:tt)*) => { $crate::utils::logging::log_msg("PLAY", "magenta", format!($($arg)*)); };
    (SWTC, $($arg:tt)*) => { $crate::utils::logging::log_msg("SWTC", "red", format!($($arg)*)); };
    (REST, $($arg:tt)*) => { $crate::utils::logging::log_msg("REST", "green", format!($($arg)*)); };
    (QUIT, $($arg:tt)*) => { $crate::utils::logging::log_msg("QUIT", "cyan", format!($($arg)*)); };
    (WARN, $($arg:tt)*) => { $crate::utils::logging::log_msg("WARN", "yellow", format!($($arg)*)); };
    (ERRO, $($arg:tt)*) => { $crate::utils::logging::log_msg("ERRO", "red", format!($($arg)*)); };
}


#[inline]
pub fn log_msg(log_type: &str, color: &str, message: String) {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let time = format!(
        "{:02}:{:02}:{:02}.{:03}",
        (now / 3600000) % 24,
        (now / 60000) % 60,
        (now / 1000) % 60,
        now % 1000
    );

    let colored_type = match color {
        "cyan" => log_type.cyan(),
        "blue" => log_type.blue(),
        "green" => log_type.green(),
        "yellow" => log_type.yellow(),
        "magenta" => log_type.magenta(),
        "red" => log_type.red(),
        _ => log_type.white(),
    };

    println!(
        "[{}] {} {}",
        time.bright_black(),
        colored_type.bold(),
        message
    );
}

