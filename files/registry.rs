//! Windows registry read helpers for Ftrack Studio.

pub const APP_KEY: &str = "Software\\Ftrack\\Ftrack Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ftrack Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ftrack Studio") },
        RegValue { name: "Version",     value: String::from("v2.2.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ftrack Studio") },
        RegValue { name: "Publisher",       value: String::from("Ftrack") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ftrack Studio\\uninstall.exe\"") },
    ]
}
