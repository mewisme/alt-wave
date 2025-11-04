use super::types::{Events, State};
use anyhow::Result;
use trayicon::{MenuBuilder, TrayIcon};

pub fn setup_tray_icon_menu(
    tray_icon: &mut TrayIcon<Events>,
    state: State,
) -> Result<()> {
    let label = match state {
        State::Running => "Running",
        State::Paused => "Paused",
    };

    tray_icon
        .set_menu(
            &MenuBuilder::<Events>::new()
                .item(label, Events::TogglePauseResume)
                .separator()
                .item("Quit", Events::Quit),
        )
        .unwrap();

    Ok(())
}

