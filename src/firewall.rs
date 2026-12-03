//! Windows Firewall and OBS. Theater Puppet receives iFacialMocap (the
//! phone's face) on UDP port 49983 inside OBS, so Windows sees obs64.exe
//! receiving. The first time OBS opens a port, Windows asks whether to allow
//! it; Cancel there adds rules that block obs64.exe, and a Block rule wins
//! over every Allow rule: the phone says it's connected, other apps receive,
//! and OBS gets nothing. Opening switches those rules to Allow and adds one
//! for the phone's port. Only rules for this OBS's obs64.exe are touched.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const PORT: u16 = 49983;
const RULE: &str = "Theater Puppet: iFacialMocap into OBS";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    /// Enabled inbound rules that block this obs64.exe
    pub blocked: Vec<String>,
    /// Our allow rule is there
    pub opened: bool,
}

fn exe(obs: &Path) -> PathBuf {
    obs.join(r"bin\64bit\obs64.exe")
}

/// This obs64.exe's enabled inbound rules (paths compared as Windows does:
/// letter case and %ProgramFiles%-style variables aside)
const RULES: &str = r#"
$exe = $env:THEATER_OBS_EXE
$rules = @(Get-NetFirewallApplicationFilter | Where-Object { $_.Program -and [Environment]::ExpandEnvironmentVariables($_.Program) -ieq $exe } |
    Get-NetFirewallRule | Where-Object { $_.Enabled -eq 'True' -and $_.Direction -eq 'Inbound' })
"#;

/// PowerShell with this OBS's obs64.exe in $env:THEATER_OBS_EXE (never in
/// the script's text), no window; its output, or its error
fn powershell(obs: &Path, script: &str) -> Result<String, String> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command"])
        .arg(format!("$ErrorActionPreference = 'Stop'\n{RULES}\n{script}"))
        .env("THEATER_OBS_EXE", exe(obs))
        .env("THEATER_RULE", RULE)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Couldn't run PowerShell to read Windows Firewall: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() {
        Ok(text)
    } else {
        Err(format!("Windows Firewall: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}

/// What Windows Firewall does with packets for this OBS (takes a few seconds)
pub fn status(obs: &Path) -> Result<Status, String> {
    let out = powershell(
        obs,
        r#"
foreach ($r in $rules) { if ($r.Action -eq 'Block') { "block`t" + $r.DisplayName } elseif ($r.DisplayName -eq $env:THEATER_RULE) { "ours" } }
"#,
    )?;
    Ok(Status {
        blocked: out.lines().filter_map(|l| l.strip_prefix("block\t")).map(str::to_string).collect(),
        opened: out.lines().any(|l| l.trim() == "ours"),
    })
}

/// Opens Windows Firewall for this OBS: run as administrator
pub fn open_here(obs: &Path) -> Result<(), String> {
    powershell(
        obs,
        r#"
foreach ($r in $rules) { if ($r.Action -eq 'Block') { Set-NetFirewallRule -Name $r.Name -Action Allow } }
foreach ($r in $rules) { if ($r.DisplayName -eq $env:THEATER_RULE) { Remove-NetFirewallRule -Name $r.Name } }
New-NetFirewallRule -DisplayName $env:THEATER_RULE -Description 'Lets Theater Puppet, inside OBS, receive the phone''s face from iFacialMocap. Added by the Theater Installer.' `
    -Direction Inbound -Action Allow -Program $exe -Protocol UDP -LocalPort 49983 -Profile Any | Out-Null
"#,
    )
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_firewall_without_administrator() {
        let windir = PathBuf::from(std::env::var_os("WINDIR").unwrap());
        // No rule names a program that isn't there
        let status = status(&windir.join("no-such-obs")).unwrap();
        assert_eq!(status, Status { blocked: vec![], opened: false });
    }
}
