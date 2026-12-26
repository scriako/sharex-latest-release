//! Windows registry read helpers for Sharex Latest Release.

pub const APP_KEY: &str = "Software\\Sharex\\Sharex Latest Release";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sharex Latest Release";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sharex Latest Release") },
        RegValue { name: "Version",     value: String::from("v1.6.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sharex Latest Release") },
        RegValue { name: "Publisher",       value: String::from("Sharex") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sharex Latest Release\\uninstall.exe\"") },
    ]
}
