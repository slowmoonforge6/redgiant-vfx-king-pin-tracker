//! Windows registry read helpers for Redgiant Vfx King Pin Tracker.

pub const APP_KEY: &str = "Software\\Redgiant\\Redgiant Vfx King Pin Tracker";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Redgiant Vfx King Pin Tracker";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Redgiant Vfx King Pin Tracker") },
        RegValue { name: "Version",     value: String::from("v2.5.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Redgiant Vfx King Pin Tracker") },
        RegValue { name: "Publisher",       value: String::from("Redgiant") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Redgiant Vfx King Pin Tracker\\uninstall.exe\"") },
    ]
}
