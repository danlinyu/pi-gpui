//! Names the build after its sources: the app looks for exactly this program
//! on a server and uploads it when it is missing.

fn main() {
    let mut files: Vec<_> = std::fs::read_dir("src")
        .expect("the sources")
        .flatten()
        .map(|entry| entry.path())
        .chain(["Cargo.toml".into()])
        .collect();
    files.sort();
    // FNV-1a: only has to tell versions of this folder apart.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for file in files {
        println!("cargo:rerun-if-changed={}", file.display());
        for byte in std::fs::read(&file).expect("a source file") {
            // A checkout on Windows may have other line ends.
            if byte != b'\r' {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rustc-env=PI_GPUI_HOST_BUILD={:08x}", hash >> 32);
}
