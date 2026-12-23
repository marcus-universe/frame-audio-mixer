//! Packs the add-on into the setup, and gives the setup its icon and the
//! manifest that keeps Windows from asking for administrator rights at start.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=FRAME_AUDIO_LINK_EXE");
    let default = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("../addon/target/release/frame-audio-link.exe");
    let addon = std::env::var_os("FRAME_AUDIO_LINK_EXE").map_or(default, PathBuf::from);
    println!("cargo:rerun-if-changed={}", addon.display());
    let Ok(addon) = addon.canonicalize() else {
        panic!("the add-on is not built yet: run `cargo build --release` in link/addon first ({} is missing)", addon.display());
    };
    println!("cargo:rustc-env=ADDON_EXE={}", addon.display());

    println!("cargo:rerun-if-changed=assets/setup.ico");
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/setup.ico");
    resource.set("ProductName", "Frame Audio Link");
    resource.set("FileDescription", "Frame Audio Link Setup");
    resource.set("LegalCopyright", "MIT License");
    resource.set_manifest(
        r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo>
</assembly>"#,
    );
    if let Err(err) = resource.compile() {
        panic!("the setup's icon and manifest could not be compiled: {err}");
    }
}
