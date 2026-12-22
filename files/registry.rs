//! Windows registry read helpers for Json Mode Sdk.

pub const APP_KEY: &str = "Software\\Json\\Json Mode Sdk";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Json Mode Sdk";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Json Mode Sdk") },
        RegValue { name: "Version",     value: String::from("v4.3.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Json Mode Sdk") },
        RegValue { name: "Publisher",       value: String::from("Json") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Json Mode Sdk\\uninstall.exe\"") },
    ]
}
