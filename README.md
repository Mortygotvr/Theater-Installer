# Theater Installer

One program to install, update and remove the Theater plugins for OBS Studio on Windows:

- **Theater Scene**, **Theater Puppet**, **Theater Buttons**, **Theater Loop**, **Theater Reader**, **Theater Control Panel** and the **Theater API** plugins (Twitch, Patreon, Ko-fi). For each one it shows the installed version and the newest one on GitHub, with **Install**, **Update** or **Remove**.
- **obs-browser** (OBS's Browser Source and Custom Browser Docks). It can be disabled, behind a disclaimer, and restored.
- **Windows Firewall for OBS:** whether it blocks OBS from receiving iFacialMocap (the phone's face, for Theater Puppet), and a button that opens it.
- **Theater Puppet for Android**, put on a phone over its USB cable: the phone it sees, its version there and the newest one, with **Install on the phone**, **Update**, **Open it on the phone** or **Remove**.

**Download:** `Theater-Installer.exe` from the [latest release](https://github.com/Mortygotvr/Theater-Installer/releases) (also in [Theater-Releases](https://github.com/Mortygotvr/Theater-Releases/releases)). It isn't signed, so Windows may say it protected your PC: click **More info**, then **Run anyway**.

## How it works

- **Releases** come from the public [Theater-Releases](https://github.com/Mortygotvr/Theater-Releases) repo. It has one release per plugin version, tagged `<plugin>-v<version>`: `theater-scene-v0.1.0`, `theater-puppet-v0.1.0`, `theater-buttons-v0.1.0`, `theater-loop-v0.1.0`, `theater-reader-v0.1.0`, `theater-control-panel-v0.1.0`, `theater-installer-v0.1.0`. Each plugin release carries its `<plugin>-<version>-windows-x64.zip`; the installer's release carries `Theater-Installer.exe`. Pre-releases count. The newest version wins, whatever the release dates.
- **Installing** puts the plugin in `C:\ProgramData\obs-studio\plugins\<plugin>`:
  1. The zip is checked against the SHA-256 that GitHub lists for it.
  2. It's unpacked beside the plugins.
  3. The folders are swapped, so a failed step leaves the plugin as it was.
  4. A `version.txt` in the plugin's folder records the version.

  Settings in `%APPDATA%\obs-studio\plugin_config\<plugin>` are never touched, not even by **Remove**.
- **Finding OBS:** the folder its installer recorded in the registry, else `C:\Program Files\obs-studio`, else Steam's copy (in each Steam library). Its version comes from `obs64.exe`. When that finds the wrong OBS or none (portable, another drive), **📁 Choose OBS folder…** picks it by hand; the choice is kept in `%LOCALAPPDATA%\Theater-Installer\obs-folder.txt` until **Find it by itself**.
- **OBS must be closed** to install, update or remove. The installer notices when OBS is open and never closes it.
- **obs-browser:** disabling renames `obs-browser.dll`, `obs-browser-page.exe` and their `.pdb` files in `obs-plugins\64bit` to `.old`. Restoring renames them back. Chromium's files stay where they are.
  - That folder is in Program Files, so the installer runs again as administrator for that step only (`Theater-Installer.exe --admin-step <disable|restore> <OBS folder> <error file>`). Windows asks you first.
  - Before you disable it, the installer points you to the Theater Control Panel's **🎭 Theater → Convert Browser Sources…**. That tool turns Browser Sources into Theater Web Sources by changing only their type, after backing up each scene collection. The installer warns you when the Control Panel isn't installed.
  - If an OBS update brings obs-browser back, the installer shows it and offers to disable it again.

- **Windows Firewall:** Theater Puppet receives iFacialMocap inside OBS, on UDP port 49983, so the firewall decides for `obs64.exe`. Cancel in Windows' "allow access?" window when OBS first opened a port adds rules that block it, and a block wins over every allow: the phone says it's connected, other apps receive, OBS gets nothing. The installer reads this OBS's enabled inbound rules (PowerShell, no administrator needed). **Open Windows Firewall for OBS** switches the ones that block to allow and adds `Theater Puppet: iFacialMocap into OBS` (inbound, UDP 49983, all profiles, this `obs64.exe` only), as administrator (`--admin-step firewall <OBS folder> <error file>`). Other programs' rules aren't touched.

- **The phone:** Theater Puppet for Android is a release in Theater-Releases like the plugins, tagged `theater-puppet-phone-v<version>`, carrying `theater-puppet-phone-<version>.apk` (built by Theater-Puppet's `android/build.py`). It goes on the phone with adb, Android's USB tool:
  - adb is the Android SDK's when the PC has one, else Google's platform-tools, downloaded from Google by **Get adb from Google** into `%LOCALAPPDATA%\Theater-Installer\platform-tools`. Theater Puppet's "📱 Puppet from Phone" source in OBS finds that adb too, for its picture over the cable.
  - While the phone section is open, the installer asks adb every 3 seconds which phones are plugged in and the app's version on the first ready one (`adb devices -l`, `dumpsys package com.theater.puppet`). A phone that hasn't allowed this computer yet is shown as such, with what to do on it.
  - **Install** downloads the APK (checked against GitHub's SHA-256) and runs `adb install -r`: an update keeps the app's settings. **Remove** is `adb uninstall`. Neither needs OBS closed.
  - Every release must be signed with the same key, or phones refuse the update until the app is removed.

## Build

```powershell
cargo build --release   # target\release\Theater-Installer.exe
cargo test
```

`build.rs` compiles in the icon, the manifest (asInvoker, per-monitor DPI) and the version details (product, description, version: Properties → Details), all with Cargo.toml's version; that needs the Windows SDK's `rc.exe`.

## Releasing a plugin

1. Build the plugin's zip with its package script.
2. Create a release in Theater-Releases tagged `<plugin>-v<version>` (pre-release while it's 0.x).
3. Attach the zip.

The installer picks the release up the next time it checks.

## License

GPL-2.0-or-later, like the Theater plugins.
