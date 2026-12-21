// Embeds the app icon in the Windows executable (Explorer, taskbar, shortcuts).
// Other platforms take the icon from their packaging (.desktop, Info.plist).
fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/rustepad.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("packaging/windows/rustepad.ico");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=could not embed the Windows icon: {error}");
        }
    }
}
