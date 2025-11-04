#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum State {
    Running,
    Paused,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Events {
    LeftClickTrayIcon,
    TogglePauseResume,
    Quit,
}

