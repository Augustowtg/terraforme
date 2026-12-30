//! O `Ctrl+C` enquanto um comando usa o terminal do terra: ele chega aos dois
//! processos, e só o comando deve parar.

/// Enquanto existir, o `Ctrl+C` não fecha o terra. Os comandos que ele abre
/// continuam recebendo o deles.
pub struct IgnoreCtrlC {
    #[cfg(unix)]
    previous: libc::sighandler_t,
}

#[cfg(windows)]
mod sys {
    use windows_sys::Win32::System::Console::{CTRL_C_EVENT, SetConsoleCtrlHandler};

    unsafe extern "system" fn handled(event: u32) -> i32 {
        (event == CTRL_C_EVENT).into()
    }

    pub fn set(ignore: bool) {
        // SAFETY: o handler é uma função estática que só compara o evento.
        unsafe { SetConsoleCtrlHandler(Some(handled), ignore.into()) };
    }
}

#[cfg(windows)]
impl IgnoreCtrlC {
    pub fn new() -> Self {
        sys::set(true);
        Self {}
    }
}

#[cfg(windows)]
impl Drop for IgnoreCtrlC {
    fn drop(&mut self) {
        sys::set(false);
    }
}

#[cfg(unix)]
extern "C" fn handled(_signal: libc::c_int) {}

#[cfg(unix)]
impl IgnoreCtrlC {
    pub fn new() -> Self {
        // Uma função vazia, e não o `SIG_IGN`: o `exec` do comando a desfaz.
        // SAFETY: o handler não faz nada, então é seguro num sinal.
        let previous = unsafe {
            libc::signal(
                libc::SIGINT,
                handled as extern "C" fn(libc::c_int) as libc::sighandler_t,
            )
        };
        Self { previous }
    }
}

#[cfg(unix)]
impl Drop for IgnoreCtrlC {
    fn drop(&mut self) {
        // SAFETY: devolve o handler que estava antes.
        unsafe { libc::signal(libc::SIGINT, self.previous) };
    }
}
