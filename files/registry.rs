//! Windows registry read helpers for Arduino Cli.

pub const APP_KEY: &str = "Software\\Arduino\\Arduino Cli";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Arduino Cli";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Arduino Cli") },
        RegValue { name: "Version",     value: String::from("v4.8.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Arduino Cli") },
        RegValue { name: "Publisher",       value: String::from("Arduino") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Arduino Cli\\uninstall.exe\"") },
    ]
}
