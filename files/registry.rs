//! Windows registry read helpers for Quest Toad Dba Suite.

pub const APP_KEY: &str = "Software\\Quest\\Quest Toad Dba Suite";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quest Toad Dba Suite";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quest Toad Dba Suite") },
        RegValue { name: "Version",     value: String::from("v1.3.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quest Toad Dba Suite") },
        RegValue { name: "Publisher",       value: String::from("Quest") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quest Toad Dba Suite\\uninstall.exe\"") },
    ]
}
