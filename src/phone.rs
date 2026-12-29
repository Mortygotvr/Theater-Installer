//! Theater Puppet for Android, put on the phone over its USB cable with adb
//! (Android's USB tool). The app's APK is a release in Theater-Releases like
//! the plugins' zips (theater-puppet-phone-v<version>, its .apk); adb is
//! Google's platform-tools, downloaded from Google into the installer's own
//! folder when the PC has none. Theater Puppet's "Puppet from Phone" source
//! finds that adb too, for its picture over the cable.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use semver::Version;

pub const APP_ID: &str = "theater-puppet-phone";
pub const APK_ENDING: &str = ".apk";
/// The app on the phone
pub const PACKAGE: &str = "com.theater.puppet";
const ACTIVITY: &str = "com.theater.puppet/android.app.NativeActivity";
/// Google's platform-tools for Windows (adb), always the newest
const PLATFORM_TOOLS: &str = "https://dl.google.com/android/repository/platform-tools-latest-windows.zip";

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// The installer's own copy of platform-tools
pub fn own_tools_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join("Theater-Installer").join("platform-tools")
}

/// adb.exe: the Android SDK's if there is one, else the installer's copy
pub fn adb() -> Option<PathBuf> {
    let sdks = ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .iter()
        .filter_map(|v| std::env::var_os(v).map(PathBuf::from))
        .chain(std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("Android").join("Sdk")))
        .map(|sdk| sdk.join("platform-tools"));
    sdks.chain(std::iter::once(own_tools_dir())).map(|d| d.join("adb.exe")).find(|p| p.is_file())
}

/// adb with `args`, no window: its output, or its error
fn run(adb: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new(adb)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("adb couldn't be started: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() && !text.contains("Failure [") {
        return Ok(text);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let err = [text.trim(), err.trim()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    Err(err.trim_start_matches("adb: error: ").trim_start_matches("error: ").to_string())
}

/// A phone adb sees
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub serial: String,
    /// "device" (ready), "unauthorized", "offline", "no permissions"…
    pub state: String,
    /// Its model, when adb says
    pub model: String,
}

impl Device {
    pub fn ready(&self) -> bool {
        self.state == "device"
    }

    pub fn name(&self) -> String {
        if self.model.is_empty() { self.serial.clone() } else { self.model.replace('_', " ") }
    }
}

/// The phone, and the app's version on it
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub devices: Vec<Device>,
    /// On the first ready phone: None not installed, Some(None) version unknown
    pub installed: Option<Option<Version>>,
}

impl Status {
    /// The phone things are done on: the first ready one
    pub fn phone(&self) -> Option<&Device> {
        self.devices.iter().find(|d| d.ready())
    }
}

/// `adb devices -l`'s lines
fn parse_devices(text: &str) -> Vec<Device> {
    text.lines()
        .skip_while(|l| !l.starts_with("List of devices"))
        .skip(1)
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let serial = words.next()?.to_string();
            let mut state = words.next()?.to_string();
            // "no permissions (…)" is two words and more
            if state == "no" {
                state = "no permissions".into();
            }
            let model = line.split_whitespace().find_map(|w| w.strip_prefix("model:")).unwrap_or_default().to_string();
            Some(Device { serial, state, model })
        })
        .collect()
}

/// `dumpsys package`'s versionName, if the app is there
fn parse_version(dumpsys: &str) -> Option<Option<Version>> {
    if !dumpsys.contains(&format!("Package [{PACKAGE}]")) {
        return None;
    }
    let name = dumpsys.lines().find_map(|l| l.trim().strip_prefix("versionName="));
    Some(name.and_then(|v| Version::parse(v.trim()).ok()))
}

/// What adb sees now (it starts adb's server the first time)
pub fn status(adb: &Path) -> Result<Status, String> {
    let devices = parse_devices(&run(adb, &["devices", "-l"])?);
    let installed = match devices.iter().find(|d| d.ready()) {
        Some(phone) => parse_version(&run(adb, &["-s", &phone.serial, "shell", "dumpsys", "package", PACKAGE]).unwrap_or_default()),
        None => None,
    };
    Ok(Status { devices, installed })
}

/// Google's platform-tools into the installer's folder; the adb in it
pub fn get_adb(progress: &dyn Fn(f32)) -> Result<PathBuf, String> {
    let dir = own_tools_dir();
    let parent = dir.parent().unwrap().to_path_buf();
    std::fs::create_dir_all(&parent).map_err(|e| format!("Couldn't make {}: {e}", parent.display()))?;
    let zip_path = std::env::temp_dir().join("Theater-Installer-platform-tools.zip");
    let asset = crate::github::Asset { name: "Android platform-tools".into(), browser_download_url: PLATFORM_TOOLS.into(), size: 0, digest: None };
    crate::github::download(&asset, &zip_path, progress)?;
    // Unpacked beside, then swapped in (the zip's top folder is platform-tools)
    let staging = parent.join("platform-tools.new");
    let _ = std::fs::remove_dir_all(&staging);
    let unpacked = unpack(&zip_path, &staging);
    let _ = std::fs::remove_file(&zip_path);
    unpacked?;
    // A running adb server holds the old adb.exe: stopped first
    if dir.join("adb.exe").is_file() {
        let _ = run(&dir.join("adb.exe"), &["kill-server"]);
        std::fs::remove_dir_all(&dir).map_err(|e| format!("Couldn't replace {}: {e}", dir.display()))?;
    }
    std::fs::rename(staging.join("platform-tools"), &dir).map_err(|e| format!("Couldn't put adb in {}: {e}", dir.display()))?;
    let _ = std::fs::remove_dir_all(&staging);
    let adb = dir.join("adb.exe");
    if adb.is_file() { Ok(adb) } else { Err("Google's platform-tools had no adb.exe in it.".into()) }
}

fn unpack(zip_path: &Path, into: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|e| format!("Couldn't open the download: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("The download isn't a zip: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("The zip is damaged: {e}"))?;
        let Some(name) = entry.enclosed_name() else { continue };
        let path = into.join(name);
        if entry.is_dir() {
            std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut out = std::fs::File::create(&path).map_err(|e| format!("Couldn't write {}: {e}", path.display()))?;
        std::io::copy(&mut entry, &mut out).map_err(|e| format!("Couldn't write {}: {e}", path.display()))?;
    }
    Ok(())
}

/// The APK onto the phone (a newer or the same version replaces the app, its settings kept)
pub fn install(adb: &Path, serial: &str, apk: &Path) -> Result<(), String> {
    let apk = apk.to_string_lossy();
    run(adb, &["-s", serial, "install", "-r", &apk]).map(|_| ()).map_err(|e| {
        if e.contains("INSTALL_FAILED_UPDATE_INCOMPATIBLE") {
            "The app on the phone was signed by someone else's build. Remove it first, then install.".to_string()
        } else if e.contains("INSTALL_FAILED_USER_RESTRICTED") || e.contains("INSTALL_FAILED_VERIFICATION_FAILURE") {
            "The phone refused it. Some phones (Xiaomi, Oppo…) ask on their screen, or need \"Install via USB\" on in Developer options.".to_string()
        } else {
            format!("The phone didn't install it: {e}")
        }
    })
}

pub fn uninstall(adb: &Path, serial: &str) -> Result<(), String> {
    run(adb, &["-s", serial, "uninstall", PACKAGE]).map(|_| ()).map_err(|e| format!("The phone didn't remove it: {e}"))
}

/// The app opened on the phone
pub fn open(adb: &Path, serial: &str) -> Result<(), String> {
    run(adb, &["-s", serial, "shell", "am", "start", "-n", ACTIVITY]).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_adbs_device_list() {
        let text = "* daemon started successfully\nList of devices attached\n\
            R58N123ABC             device usb:1-1 product:a52q model:SM_A525F device:a52q transport_id:1\n\
            emulator-5554          device product:sdk_gphone64_x86_64 model:sdk_gphone64_x86_64 device:emu64xa transport_id:2\n\
            ZY22ABCD               unauthorized usb:1-2 transport_id:3\n\
            0123456789             no permissions (missing udev rules?); see [http://developer.android.com/tools/device.html]\n\n";
        let d = parse_devices(text);
        assert_eq!(d.len(), 4);
        assert_eq!(d[0], Device { serial: "R58N123ABC".into(), state: "device".into(), model: "SM_A525F".into() });
        assert_eq!(d[0].name(), "SM A525F");
        assert!(d[1].ready());
        assert_eq!(d[2].state, "unauthorized");
        assert_eq!(d[2].name(), "ZY22ABCD");
        assert_eq!(d[3].state, "no permissions");
        assert!(parse_devices("List of devices attached\n\n").is_empty());
    }

    /// Google's real platform-tools: downloaded into the installer's folder,
    /// its adb runs and lists devices. Online: cargo test -- --ignored
    #[test]
    #[ignore]
    fn googles_platform_tools_download_and_adb_runs() {
        let adb = get_adb(&|_| {}).unwrap();
        assert_eq!(adb, own_tools_dir().join("adb.exe"));
        let s = status(&adb).unwrap();
        println!("devices: {:?}", s.devices);
        let _ = run(&adb, &["kill-server"]);
    }

    #[test]
    fn reads_the_apps_version_on_the_phone() {
        let there = "Packages:\n  Package [com.theater.puppet] (a1b2c3):\n    userId=10234\n    versionCode=100 minSdk=26 targetSdk=34\n    versionName=0.1.0\n";
        assert_eq!(parse_version(there), Some(Some(Version::new(0, 1, 0))));
        assert_eq!(parse_version("Packages:\n  Package [com.theater.puppet] (x):\n"), Some(None));
        assert_eq!(parse_version("Unable to find package: com.theater.puppet\n"), None);
    }
}
