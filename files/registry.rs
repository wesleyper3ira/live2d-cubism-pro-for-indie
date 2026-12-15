//! Windows registry read helpers for Live2D Cubism Pro For Indie.

pub const APP_KEY: &str = "Software\\Live2D\\Live2D Cubism Pro For Indie";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Live2D Cubism Pro For Indie";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Live2D Cubism Pro For Indie") },
        RegValue { name: "Version",     value: String::from("v1.1.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Live2D Cubism Pro For Indie") },
        RegValue { name: "Publisher",       value: String::from("Live2D") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Live2D Cubism Pro For Indie\\uninstall.exe\"") },
    ]
}
