//! Windows registry read helpers for Presonus Studio One 7 Prime.

pub const APP_KEY: &str = "Software\\Presonus\\Presonus Studio One 7 Prime";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Presonus Studio One 7 Prime";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Presonus Studio One 7 Prime") },
        RegValue { name: "Version",     value: String::from("v3.3.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Presonus Studio One 7 Prime") },
        RegValue { name: "Publisher",       value: String::from("Presonus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Presonus Studio One 7 Prime\\uninstall.exe\"") },
    ]
}
