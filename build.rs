// The .exe's resources: its icon, its manifest (asInvoker: the installer runs
// as you and asks Windows for permission only when a step needs it:
// obs-browser lives in Program Files) and its version details (product,
// description, version: what Windows shows in the file's Properties → Details).
// An unsigned program with none of these looks more like malware to Windows
// Defender's and SmartScreen's guesses, so they're written here from
// Cargo.toml, with the version always the package's.
use std::path::Path;

fn main() {
    for f in ["assets/installer.ico", "assets/installer.manifest", "Cargo.toml"] {
        println!("cargo:rerun-if-changed={f}");
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let mut n: Vec<u16> = version.split(['.', '-', '+']).filter_map(|p| p.parse().ok()).collect();
    n.resize(4, 0);
    let (dotted, commas) = (format!("{}.{}.{}.{}", n[0], n[1], n[2], n[3]), format!("{},{},{},{}", n[0], n[1], n[2], n[3]));
    let out = std::env::var("OUT_DIR").unwrap();
    let assets = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets");

    // The manifest, its assembly version the package's
    let manifest = std::fs::read_to_string(assets.join("installer.manifest")).unwrap().replace("VERSION_DOTTED", &dotted);
    let manifest_path = Path::new(&out).join("installer.manifest");
    std::fs::write(&manifest_path, manifest).unwrap();

    let path = |p: &Path| p.display().to_string().replace('\\', "\\\\");
    let rc = format!(
        r#"#include <winver.h>
1 ICON "{icon}"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {commas}
PRODUCTVERSION {commas}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS VOS_NT_WINDOWS32
FILETYPE VFT_APP
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "Mortygotvr"
            VALUE "FileDescription", "Theater Installer: installs, updates and removes the Theater plugins for OBS Studio"
            VALUE "FileVersion", "{version}"
            VALUE "InternalName", "Theater-Installer"
            VALUE "LegalCopyright", "GPL-2.0-or-later"
            VALUE "OriginalFilename", "Theater-Installer.exe"
            VALUE "ProductName", "Theater Installer"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#,
        icon = path(&assets.join("installer.ico")),
        manifest = path(&manifest_path),
    );
    let rc_path = Path::new(&out).join("installer.rc");
    std::fs::write(&rc_path, rc).unwrap();
    embed_resource::compile(&rc_path, embed_resource::NONE).manifest_required().unwrap();
}
