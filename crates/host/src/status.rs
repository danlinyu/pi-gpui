//! How this machine is doing, for the app's panel about it. Read only when
//! asked: nothing is measured in the background. What a system does not tell
//! is left out (`null`), so the app shows the rest.

use std::path::Path;

use serde_json::{Value, json};

pub fn status() -> Value {
    let (memory_total, memory_used) = memory().unzip();
    let (disk_total, disk_free) =
        disk(&crate::sessions::home_directory().unwrap_or_else(|| "/".into())).unzip();
    json!({
        "name": host_name(),
        "system": system(),
        "arch": std::env::consts::ARCH,
        "cores": std::thread::available_parallelism().ok().map(|cores| cores.get()),
        "load": load(),
        "uptime": uptime(),
        "memory_total": memory_total,
        "memory_used": memory_used,
        "disk_total": disk_total,
        "disk_free": disk_free,
    })
}

fn host_name() -> Option<String> {
    let mut buffer = [0u8; 256];
    // SAFETY: the length leaves room for the final zero, which a name that
    // was cut may lack.
    let result = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len() - 1) };
    if result != 0 {
        return None;
    }
    let end = buffer.iter().position(|byte| *byte == 0)?;
    let name = String::from_utf8_lossy(&buffer[..end]).into_owned();
    (!name.is_empty()).then_some(name)
}

/// The average number of busy cores over the last minute.
fn load() -> Option<f64> {
    let mut averages = [0f64; 1];
    // SAFETY: room for the one value asked for.
    let read = unsafe { libc::getloadavg(averages.as_mut_ptr(), 1) };
    (read == 1).then_some(averages[0])
}

/// Size and free bytes of the disk `path` is on; free means for this user.
fn disk(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::ffi::OsStrExt as _;

    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: a zeroed statvfs is valid, and the call only writes into it.
    let stats = unsafe {
        let mut stats: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(path.as_ptr(), &mut stats) != 0 {
            return None;
        }
        stats
    };
    // The fields have other widths on other systems.
    #[allow(clippy::unnecessary_cast)]
    let (unit, all, free) = (
        stats.f_frsize as u64,
        stats.f_blocks as u64,
        stats.f_bavail as u64,
    );
    Some((all.checked_mul(unit)?, free.checked_mul(unit)?))
}

#[cfg(target_os = "linux")]
fn system() -> Option<String> {
    let release = std::fs::read_to_string("/etc/os-release").ok()?;
    os_release_name(&release)
}

/// `PRETTY_NAME="Ubuntu 24.04.1 LTS"` → `Ubuntu 24.04.1 LTS`.
#[cfg(any(target_os = "linux", test))]
fn os_release_name(release: &str) -> Option<String> {
    let name = release
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))?
        .trim()
        .trim_matches(['"', '\'']);
    (!name.is_empty()).then(|| name.to_string())
}

/// Seconds since the machine started.
#[cfg(target_os = "linux")]
fn uptime() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/uptime").ok()?;
    Some(text.split_whitespace().next()?.parse::<f64>().ok()? as u64)
}

/// All memory and what is in use, in bytes.
#[cfg(target_os = "linux")]
fn memory() -> Option<(u64, u64)> {
    meminfo(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

/// `MemAvailable` counts caches the system gives back, as `free` does.
#[cfg(any(target_os = "linux", test))]
fn meminfo(text: &str) -> Option<(u64, u64)> {
    let bytes = |name: &str| {
        text.lines().find_map(|line| {
            let kilobytes = line.strip_prefix(name)?.strip_prefix(':')?;
            let number = kilobytes.split_whitespace().next()?;
            number.parse::<u64>().ok()?.checked_mul(1024)
        })
    };
    let total = bytes("MemTotal")?;
    Some((total, total.saturating_sub(bytes("MemAvailable")?)))
}

#[cfg(target_os = "macos")]
fn system() -> Option<String> {
    let mut buffer = [0u8; 64];
    let length = sysctl(c"kern.osproductversion", &mut buffer)?;
    let version = String::from_utf8_lossy(&buffer[..length]);
    Some(format!("macOS {}", version.trim_end_matches('\0')))
}

#[cfg(target_os = "macos")]
fn uptime() -> Option<u64> {
    // A `timeval`: its seconds are the first eight bytes.
    let mut buffer = [0u8; 16];
    sysctl(c"kern.boottime", &mut buffer)?;
    let started = u64::from_ne_bytes(buffer[..8].try_into().ok()?);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    now.checked_sub(started)
}

/// Used is what Activity Monitor calls so: memory of apps, wired and
/// compressed. Cached files are free when something needs them.
#[cfg(target_os = "macos")]
fn memory() -> Option<(u64, u64)> {
    let mut buffer = [0u8; 8];
    sysctl(c"hw.memsize", &mut buffer)?;
    let total = u64::from_ne_bytes(buffer);
    // SAFETY: a zeroed vm_statistics64 is valid, and `count` says how many
    // integers of room it has.
    #[allow(deprecated)] // The replacement is another crate.
    let (stats, page) = unsafe {
        let mut stats: libc::vm_statistics64 = std::mem::zeroed();
        let mut count = libc::HOST_VM_INFO64_COUNT;
        let result = libc::host_statistics64(
            libc::mach_host_self(),
            libc::HOST_VM_INFO64,
            (&raw mut stats).cast(),
            &mut count,
        );
        if result != libc::KERN_SUCCESS {
            return None;
        }
        (stats, libc::sysconf(libc::_SC_PAGESIZE))
    };
    let pages = (u64::from(stats.internal_page_count)
        + u64::from(stats.wire_count)
        + u64::from(stats.compressor_page_count))
    .saturating_sub(u64::from(stats.purgeable_count));
    let used = pages.checked_mul(u64::try_from(page).ok()?)?;
    Some((total, used.min(total)))
}

#[cfg(target_os = "macos")]
fn sysctl(name: &std::ffi::CStr, buffer: &mut [u8]) -> Option<usize> {
    let mut length = buffer.len();
    // SAFETY: the system writes at most `length` bytes into the buffer.
    let result = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            buffer.as_mut_ptr().cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    (result == 0).then_some(length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_files_are_understood() {
        let release = "NAME=\"Ubuntu\"\nPRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\nID=ubuntu\n";
        assert_eq!(
            os_release_name(release).as_deref(),
            Some("Ubuntu 24.04.1 LTS")
        );
        assert_eq!(os_release_name("ID=arch\n"), None);
        let text = "MemTotal:  8000 kB\nMemFree:  100 kB\nMemAvailable:  6000 kB\n";
        assert_eq!(meminfo(text), Some((8000 * 1024, 2000 * 1024)));
        // Kernels before 3.14 have no MemAvailable.
        assert_eq!(meminfo("MemTotal: 8000 kB\nMemFree: 100 kB\n"), None);
    }

    #[test]
    fn this_machine_tells_about_itself() {
        let status = status();
        for name in [
            "system",
            "cores",
            "load",
            "uptime",
            "memory_used",
            "disk_free",
        ] {
            assert!(!status[name].is_null(), "{name}: {status}");
        }
        assert!(status["memory_used"].as_u64() <= status["memory_total"].as_u64());
        assert!(status["disk_free"].as_u64() <= status["disk_total"].as_u64());
    }
}
