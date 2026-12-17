//! Embeds the application icon and version information in Windows executables.

const ICON: &str = "../../assets/icon/app_icon.ico";

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={ICON}");

    // Build scripts run on the host, so check the target rather than `cfg!(windows)`.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon(ICON)
            .compile()?;
    }
    Ok(())
}
