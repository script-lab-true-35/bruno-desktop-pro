//! Windows registry read helpers for Bruno Desktop Pro.

pub const APP_KEY: &str = "Software\\Bruno\\Bruno Desktop Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bruno Desktop Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bruno Desktop Pro") },
        RegValue { name: "Version",     value: String::from("v4.9.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bruno Desktop Pro") },
        RegValue { name: "Publisher",       value: String::from("Bruno") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bruno Desktop Pro\\uninstall.exe\"") },
    ]
}
