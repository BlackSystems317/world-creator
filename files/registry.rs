//! Windows registry read helpers for World Creator.

pub const APP_KEY: &str = "Software\\World\\World Creator";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\World Creator";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\World Creator") },
        RegValue { name: "Version",     value: String::from("v3.4.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("World Creator") },
        RegValue { name: "Publisher",       value: String::from("World") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\World Creator\\uninstall.exe\"") },
    ]
}
