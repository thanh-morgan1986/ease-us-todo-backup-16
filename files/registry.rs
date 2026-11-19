//! Windows registry read helpers for Ease Us Todo Backup 16.

pub const APP_KEY: &str = "Software\\Ease\\Ease Us Todo Backup 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ease Us Todo Backup 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ease Us Todo Backup 16") },
        RegValue { name: "Version",     value: String::from("v1.1.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ease Us Todo Backup 16") },
        RegValue { name: "Publisher",       value: String::from("Ease") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ease Us Todo Backup 16\\uninstall.exe\"") },
    ]
}
