//! Windows registry read helpers for Cross Dj Pro.

pub const APP_KEY: &str = "Software\\Cross\\Cross Dj Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cross Dj Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cross Dj Pro") },
        RegValue { name: "Version",     value: String::from("v1.1.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cross Dj Pro") },
        RegValue { name: "Publisher",       value: String::from("Cross") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cross Dj Pro\\uninstall.exe\"") },
    ]
}
