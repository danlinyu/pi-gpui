//! A pseudo-terminal for `pi auth login`, which needs a terminal to ask its
//! questions: a Unix pty here, a Windows ConPTY there. The app shows what the
//! child prints and writes the answers back.
//!
//! The terminal is 40 rows by 200 columns, wide enough that pi's lines do not
//! wrap.

use std::ffi::OsString;
use std::fs::File;
use std::path::Path;

const ROWS: u16 = 40;
const COLUMNS: u16 = 200;

/// What the child has done since the last look.
pub enum Status {
    Running,
    Exited(Option<i32>),
}

pub struct Pty {
    /// What the user types, written to the child.
    pub input: File,
    /// What the child prints (a second handle to the same terminal).
    pub reader: File,
    pub child: Child,
    /// The ConPTY console on Windows; it must outlive the child. Unit elsewhere.
    pub keep_alive: KeepAlive,
}

#[cfg(unix)]
pub type KeepAlive = ();
#[cfg(target_os = "windows")]
pub type KeepAlive = windows_impl::Console;

pub fn spawn(program: &Path, args: &[OsString], env: &[(&str, OsString)]) -> std::io::Result<Pty> {
    spawn_sized(program, args, env, None, ROWS, COLUMNS)
}

pub fn spawn_sized(
    program: &Path,
    args: &[OsString],
    env: &[(&str, OsString)],
    cwd: Option<&Path>,
    rows: u16,
    cols: u16,
) -> std::io::Result<Pty> {
    #[cfg(unix)]
    {
        unix::spawn(program, args, env, cwd, rows, cols)
    }
    #[cfg(target_os = "windows")]
    {
        windows_impl::spawn(program, args, env, cwd, rows, cols)
    }
}

impl Pty {
    pub fn resize(&self, rows: u16, cols: u16) {
        #[cfg(unix)]
        {
            unix::resize(&self.input, rows, cols);
        }
        #[cfg(target_os = "windows")]
        {
            windows_impl::resize(&self.keep_alive, rows, cols);
        }
    }
}

/// The child process of a pty, on either platform.
pub enum Child {
    #[cfg(unix)]
    Unix(std::process::Child),
    #[cfg(target_os = "windows")]
    Windows(windows_impl::Child),
}

impl Child {
    pub fn try_wait(&mut self) -> Status {
        match self {
            #[cfg(unix)]
            Child::Unix(child) => match child.try_wait() {
                Ok(Some(status)) => Status::Exited(status.code()),
                Ok(None) => Status::Running,
                Err(_) => Status::Exited(None),
            },
            #[cfg(target_os = "windows")]
            Child::Windows(child) => child.try_wait(),
        }
    }

    pub fn kill(&mut self) {
        match self {
            #[cfg(unix)]
            Child::Unix(child) => {
                child.kill().ok();
            }
            #[cfg(target_os = "windows")]
            Child::Windows(child) => child.kill(),
        }
    }
}

#[cfg(unix)]
mod unix {
    use std::ffi::OsString;
    use std::fs::File;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::process::CommandExt as _;
    use std::path::Path;
    use std::process::{Command, Stdio};

    use super::{Child, Pty};

    pub fn spawn(
        program: &Path,
        args: &[OsString],
        env: &[(&str, OsString)],
        cwd: Option<&Path>,
        rows: u16,
        cols: u16,
    ) -> std::io::Result<Pty> {
        let (master, slave) = open_pty(rows, cols)?;
        let mut command = Command::new(program);
        command.args(args);
        if let Some(dir) = cwd {
            command.current_dir(dir);
        }
        for (key, value) in env {
            command.env(*key, value);
        }
        command
            .stdin(Stdio::from(slave.try_clone()?))
            .stdout(Stdio::from(slave.try_clone()?))
            .stderr(Stdio::from(slave));
        // SAFETY: only async-signal-safe calls between fork and exec.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = command.spawn()?;
        // The parent's copies of the slave are closed now (dropped with
        // `command`), so reading the master ends when the child exits.
        drop(command);
        let reader = File::from(master);
        let input = reader.try_clone()?;
        Ok(Pty {
            input,
            reader,
            child: Child::Unix(child),
            keep_alive: (),
        })
    }

    pub fn resize(master: &File, rows: u16, cols: u16) {
        let size = libc::winsize {
            ws_row: rows.max(1),
            ws_col: cols.max(1),
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: `master` is a live pty master descriptor.
        unsafe {
            let _ = libc::ioctl(master.as_raw_fd(), libc::TIOCSWINSZ as _, &size);
        }
    }

    /// A pseudo-terminal of `cols` by `rows`.
    fn open_pty(rows: u16, cols: u16) -> std::io::Result<(OwnedFd, OwnedFd)> {
        let mut master = -1;
        let mut slave = -1;
        let size = libc::winsize {
            ws_row: rows.max(1),
            ws_col: cols.max(1),
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: openpty writes two descriptors we then own.
        let result = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &size as *const libc::winsize as *mut libc::winsize,
            )
        };
        if result != 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: both descriptors are open and owned by nobody else.
        let (master, slave) =
            unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) };
        // The master must not leak into the child.
        // SAFETY: setting FD_CLOEXEC on a descriptor we own.
        unsafe { libc::fcntl(master.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
        Ok((master, slave))
    }
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use std::ffi::{OsStr, OsString};
    use std::fs::File;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt as _;
    use std::os::windows::io::{FromRawHandle, RawHandle};
    use std::path::Path;

    use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows::Win32::System::Console::{
        COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON, ResizePseudoConsole,
    };
    use windows::Win32::System::Pipes::CreatePipe;
    use windows::Win32::System::Threading::{
        CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DeleteProcThreadAttributeList,
        EXTENDED_STARTUPINFO_PRESENT, InitializeProcThreadAttributeList,
        LPPROC_THREAD_ATTRIBUTE_LIST, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, PROCESS_INFORMATION,
        STARTF_USESTDHANDLES, STARTUPINFOEXW, UpdateProcThreadAttribute,
    };
    use windows::core::{PCWSTR, PWSTR};

    use super::{Pty, Status};

    /// The ConPTY side of the terminal. It must stay open while the child runs.
    pub struct Console(HPCON);

    // The handle is process-local and only used from the thread that owns it.
    unsafe impl Send for Console {}

    impl Drop for Console {
        fn drop(&mut self) {
            // SAFETY: we own the console and close it once.
            unsafe { ClosePseudoConsole(self.0) };
        }
    }

    /// The child process, as a Win32 handle instead of a `std::process::Child`
    /// (ConPTY needs `CreateProcessW` directly).
    pub struct Child {
        process: HANDLE,
        exited: Option<Option<i32>>,
    }

    // HANDLE is process-local and this one is only used from one thread at a
    // time (behind the mutex in pi_auth).
    unsafe impl Send for Child {}

    impl Drop for Child {
        fn drop(&mut self) {
            // SAFETY: we own the handle and close it once.
            unsafe {
                let _ = CloseHandle(self.process);
            }
        }
    }

    impl Child {
        pub fn try_wait(&mut self) -> Status {
            if let Some(code) = self.exited {
                return match code {
                    Some(code) => Status::Exited(Some(code)),
                    None => Status::Exited(None),
                };
            }
            const STILL_ACTIVE: u32 = 259;
            let mut code = 0u32;
            // SAFETY: the handle is valid for the life of this value.
            let read = unsafe {
                windows::Win32::System::Threading::GetExitCodeProcess(self.process, &mut code)
            };
            if read.is_err() || code == STILL_ACTIVE {
                return Status::Running;
            }
            self.exited = Some(Some(code as i32));
            Status::Exited(Some(code as i32))
        }

        pub fn kill(&mut self) {
            // SAFETY: the handle is valid; a process that already exited makes
            // TerminateProcess fail, which is fine.
            unsafe {
                let _ = windows::Win32::System::Threading::TerminateProcess(self.process, 1);
            }
        }
    }

    pub fn spawn(
        program: &Path,
        args: &[OsString],
        env: &[(&str, OsString)],
        cwd: Option<&Path>,
        rows: u16,
        cols: u16,
    ) -> std::io::Result<Pty> {
        let (input_read, input_write) = pipe()?;
        let (output_read, output_write) = pipe()?;

        // SAFETY: the two pipe ends are open; on success the console owns them
        // and we close our copies right after.
        let console = unsafe {
            CreatePseudoConsole(
                COORD {
                    X: cols.max(1) as i16,
                    Y: rows.max(1) as i16,
                },
                input_read,
                output_write,
                0,
            )
        }
        .map_err(|error| std::io::Error::other(error.to_string()))?;
        // SAFETY: the console took its own references to these ends.
        unsafe {
            let _ = CloseHandle(input_read);
            let _ = CloseHandle(output_write);
        }
        let console = Console(console);

        let mut command_line = command_line(program, args)?;
        let environment = environment_block(env);
        let cwd_wide: Option<Vec<u16>> = cwd.map(|dir| {
            dir.as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        });
        let cwd_ptr = cwd_wide
            .as_ref()
            .map_or(PCWSTR::null(), |buf| PCWSTR(buf.as_ptr()));
        let attributes = AttributeList::new(console.0)?;
        let mut process = PROCESS_INFORMATION::default();
        let mut startup: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
        startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        startup.lpAttributeList = attributes.list;
        // No handles of ours: with an output that goes to a file or a pipe
        // the child would write there instead of into its console.
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = INVALID_HANDLE_VALUE;
        startup.StartupInfo.hStdOutput = INVALID_HANDLE_VALUE;
        startup.StartupInfo.hStdError = INVALID_HANDLE_VALUE;

        // SAFETY: the command line is null-terminated and mutable, the
        // environment block is null-terminated, and every out-pointer is valid
        // for the duration of the call.
        let created = unsafe {
            CreateProcessW(
                PCWSTR::null(),
                Some(PWSTR(command_line.as_mut_ptr())),
                None,
                None,
                false,
                EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
                Some(environment.as_ptr() as *const std::ffi::c_void),
                cwd_ptr,
                &startup.StartupInfo,
                &mut process,
            )
        };
        if let Err(error) = created {
            return Err(std::io::Error::other(error.to_string()));
        }
        // The thread handle is not needed; the process handle is.
        // SAFETY: both handles were returned by CreateProcessW and are ours.
        unsafe {
            let _ = CloseHandle(process.hThread);
        }

        // SAFETY: the pipes are open and nobody else owns these ends.
        let input = unsafe { File::from_raw_handle(input_write.0 as RawHandle) };
        let reader = unsafe { File::from_raw_handle(output_read.0 as RawHandle) };
        Ok(Pty {
            input,
            reader,
            child: super::Child::Windows(Child {
                process: process.hProcess,
                exited: None,
            }),
            keep_alive: console,
        })
    }

    pub fn resize(console: &Console, rows: u16, cols: u16) {
        // SAFETY: `console.0` is a live HPCON.
        unsafe {
            let _ = ResizePseudoConsole(
                console.0,
                COORD {
                    X: cols.max(1) as i16,
                    Y: rows.max(1) as i16,
                },
            );
        }
    }

    fn pipe() -> std::io::Result<(HANDLE, HANDLE)> {
        let mut read = HANDLE(std::ptr::null_mut());
        let mut write = HANDLE(std::ptr::null_mut());
        // SAFETY: CreatePipe writes the two handles into our variables.
        unsafe { CreatePipe(&mut read, &mut write, None, 0) }
            .map_err(|error| std::io::Error::other(error.to_string()))?;
        Ok((read, write))
    }

    /// The process-wide attribute list that carries the HPCON to the child.
    struct AttributeList {
        list: LPPROC_THREAD_ATTRIBUTE_LIST,
        _buffer: Vec<usize>,
    }

    impl AttributeList {
        fn new(console: HPCON) -> std::io::Result<Self> {
            let mut size = 0usize;
            // SAFETY: a null list with a size out-pointer asks for the size;
            // the call is expected to fail with ERROR_INSUFFICIENT_BUFFER.
            let _ = unsafe { InitializeProcThreadAttributeList(None, 1, None, &mut size) }.ok();
            if size == 0 {
                return Err(std::io::Error::other(
                    "could not size the process attribute list",
                ));
            }
            let words = size.div_ceil(size_of::<usize>());
            let mut buffer = vec![0usize; words];
            let list = LPPROC_THREAD_ATTRIBUTE_LIST(buffer.as_mut_ptr().cast());
            // SAFETY: the buffer is large enough (the API said so) and lives
            // until the attribute list is deleted in Drop.
            unsafe {
                InitializeProcThreadAttributeList(Some(list), 1, None, &mut size)
                    .and_then(|()| {
                        UpdateProcThreadAttribute(
                            list,
                            0,
                            PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                            // The handle itself, not a pointer to it. With a
                            // pointer the child starts without this console
                            // and nothing it prints arrives.
                            Some(console.0 as *const std::ffi::c_void),
                            size_of::<HPCON>(),
                            None,
                            None,
                        )
                    })
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
            }
            // The buffer must stay alive as long as the list points into it.
            Ok(Self {
                list,
                _buffer: buffer,
            })
        }
    }

    impl Drop for AttributeList {
        fn drop(&mut self) {
            // SAFETY: the list was initialized once and is deleted once; its
            // buffer is still owned by this struct.
            unsafe { DeleteProcThreadAttributeList(self.list) };
        }
    }

    /// `cmd.exe` expands `%NAME%` and can split at `&` whatever the quoting,
    /// so a batch file is started only with a path and arguments that have
    /// none of its special characters. pi's arguments here are fixed words
    /// and a provider name.
    fn safe_for_cmd(text: &OsStr) -> bool {
        !text
            .to_string_lossy()
            .chars()
            .any(|character| "%\"&|<>^!\r\n".contains(character))
    }

    /// `program args…`, quoted the way `CreateProcessW` parses it and null
    /// terminated.
    fn command_line(program: &Path, args: &[OsString]) -> std::io::Result<Vec<u16>> {
        let mut line = Vec::new();
        let batch = program
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("cmd") || extension.eq_ignore_ascii_case("bat")
            });
        if batch {
            if !safe_for_cmd(program.as_os_str()) || !args.iter().all(|arg| safe_for_cmd(arg)) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "cmd.exe cannot be given this path or argument safely",
                ));
            }
            // npm installs pi as `pi.cmd`; CreateProcess cannot start that
            // directly, so run it through the command interpreter.
            let interpreter =
                std::env::var_os("ComSpec").unwrap_or_else(|| OsString::from("cmd.exe"));
            push_quoted(&mut line, &interpreter);
            line.extend(" /d /s /c ".encode_utf16());
            // `/s` means "strip exactly the outer quotes and use the rest".
            // Every part inside is quoted, so spaces and brackets are text.
            line.push(b'"' as u16);
            let parts =
                std::iter::once(program.as_os_str()).chain(args.iter().map(OsString::as_os_str));
            for (index, part) in parts.enumerate() {
                if index > 0 {
                    line.push(b' ' as u16);
                }
                line.push(b'"' as u16);
                line.extend(part.encode_wide());
                line.push(b'"' as u16);
            }
            line.push(b'"' as u16);
        } else {
            push_quoted(&mut line, program.as_os_str());
            for arg in args {
                line.push(b' ' as u16);
                push_quoted(&mut line, arg);
            }
        }
        line.push(0);
        Ok(line)
    }

    /// One argument, quoted as `CommandLineToArgvW` and `cmd` expect it.
    fn push_quoted(line: &mut Vec<u16>, argument: &OsStr) {
        let wide: Vec<u16> = argument.encode_wide().collect();
        let plain = !wide.is_empty()
            && !wide
                .iter()
                .any(|character| [b' ', b'\t', b'"'].contains(&(*character as u8)));
        if plain {
            line.extend(wide);
            return;
        }
        line.push(b'"' as u16);
        let mut backslashes = 0;
        for character in wide {
            match character {
                character if character == b'\\' as u16 => backslashes += 1,
                character if character == b'"' as u16 => {
                    line.extend(std::iter::repeat_n(b'\\' as u16, backslashes * 2 + 1));
                    line.push(b'"' as u16);
                    backslashes = 0;
                }
                character => {
                    line.extend(std::iter::repeat_n(b'\\' as u16, backslashes));
                    backslashes = 0;
                    line.push(character);
                }
            }
        }
        line.extend(std::iter::repeat_n(b'\\' as u16, backslashes * 2));
        line.push(b'"' as u16);
    }

    /// The parent's environment with `env` applied, as `CreateProcessW` wants
    /// it: sorted, `KEY=VALUE` entries, double null terminated.
    fn environment_block(env: &[(&str, OsString)]) -> Vec<u16> {
        let mut variables: Vec<(OsString, OsString)> = std::env::vars_os()
            .filter(|(key, _)| {
                !env.iter()
                    .any(|(name, _)| key.to_string_lossy().eq_ignore_ascii_case(name))
            })
            .collect();
        for (key, value) in env {
            variables.push((OsString::from(*key), value.clone()));
        }
        variables.sort_by(|left, right| {
            left.0
                .to_string_lossy()
                .to_uppercase()
                .cmp(&right.0.to_string_lossy().to_uppercase())
        });
        let mut block = Vec::new();
        for (key, value) in variables {
            block.extend(key.encode_wide());
            block.push(b'=' as u16);
            block.extend(value.encode_wide());
            block.push(0);
        }
        block.push(0);
        block
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn line(program: &str, args: &[&str]) -> std::io::Result<String> {
            let args: Vec<OsString> = args.iter().map(OsString::from).collect();
            let mut line = command_line(Path::new(program), &args)?;
            line.pop();
            Ok(String::from_utf16_lossy(&line))
        }

        #[test]
        fn a_batch_file_runs_through_cmd_with_every_part_quoted() {
            let line = line(
                r"C:\Program Files (x86)\nodejs\pi.cmd",
                &["auth", "login", "github-copilot"],
            )
            .unwrap();
            assert!(line.ends_with(
                r#" /d /s /c ""C:\Program Files (x86)\nodejs\pi.cmd" "auth" "login" "github-copilot"""#
            ));
        }

        #[test]
        fn cmd_special_characters_are_refused_for_a_batch_file() {
            assert!(line(r"C:\pi.cmd", &["auth", "login", "a&calc"]).is_err());
            assert!(line(r"C:\pi.cmd", &["%PATH%"]).is_err());
            assert!(line(r"C:\R&D\pi.cmd", &["auth"]).is_err());
            // A real program gets the plain quoting and takes anything.
            assert!(line(r"C:\pi.exe", &["a&b", "two words"]).is_ok());
        }
    }
}
