use std::process::{Child, Command, Stdio};

pub fn spawn_browser(url: &str) -> std::io::Result<Child> {
    let mut command = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(target_os = "windows") {
        let mut command = Command::new("rundll32.exe");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else {
        Command::new("xdg-open")
    };
    command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

pub fn open_url(url: &str) -> Result<(), String> {
    let mut child = spawn_browser(url).map_err(|_| "could not open the browser".to_string())?;
    let _ = std::thread::Builder::new()
        .name("wikid-browser".into())
        .spawn(move || {
            let _ = child.wait();
        });
    Ok(())
}
