//! `pi-gpui-host`: runs on another machine and keeps pi alive for Pi GPUI.
//! The app installs and starts it over ssh; nobody has to call it by hand.

#[cfg(unix)]
fn main() {
    use pi_gpui_host::{VERSION, protocol::PROTOCOL, start};

    let command = std::env::args().nth(1).unwrap_or_default();
    let result = match command.as_str() {
        "connect" => start::connect(),
        "daemon" => start::run_daemon(),
        "environment" => {
            start::print_environment();
            Ok(())
        }
        "--version" => {
            println!("{VERSION} (protocol {PROTOCOL})");
            Ok(())
        }
        _ => {
            eprintln!(
                "Pi GPUI starts this program over ssh to run pi on this machine.\n\
                 It keeps its files in ~/.pi-gpui; delete that folder to remove it."
            );
            std::process::exit(2);
        }
    };
    if let Err(error) = result {
        eprintln!("pi-gpui-host: {error}");
        std::process::exit(1);
    }
}

#[cfg(not(unix))]
fn main() {
    eprintln!("pi-gpui-host runs on macOS and Linux only");
    std::process::exit(2);
}
