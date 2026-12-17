//! Windows: the program file carries the app's icon and its name and version
//! (Explorer, the taskbar, Task Manager). Microsoft's resource compiler from
//! the Windows SDK does it; no C compiler is involved. Elsewhere nothing: the
//! macOS bundle has its own icon, and Linux gets it from the menu entry
//! (`linux/add-to-menu.sh`).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/AppIcon.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/AppIcon.ico")
            .set("ProductName", "ePubLift")
            .set("FileDescription", "ePubLift")
            .set("OriginalFilename", "ePubLift.exe")
            .set("LegalCopyright", "AGPL-3.0-or-later")
            .compile()
            .expect("the icon and version resource");
    }
}
