//! Windows registry read helpers for Rx 11 Audio Editor.

pub const APP_KEY: &str = "Software\\Rx\\Rx 11 Audio Editor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rx 11 Audio Editor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rx 11 Audio Editor") },
        RegValue { name: "Version",     value: String::from("v4.1.4") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rx 11 Audio Editor") },
        RegValue { name: "Publisher",       value: String::from("Rx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rx 11 Audio Editor\\uninstall.exe\"") },
    ]
}
