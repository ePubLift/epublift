//! Windows: the program file carries the app's icon and its name and version
//! (Explorer, the taskbar, Task Manager). Microsoft's resource compiler from
//! the Windows SDK does it; no C compiler is involved. Elsewhere nothing: the
//! macOS bundle has its own icon, and Linux gets it from the menu entry
//! (`linux/add-to-menu.sh`).

/// What the window library also asks for at start, said in the file, where
/// Windows (and the Store's certification kit) looks first: sharp on every
/// display, and no administrator rights.
#[cfg(windows)]
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#;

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
            .set_manifest(MANIFEST)
            .compile()
            .expect("the icon and version resource");
    }
}
