//! Windows registry read helpers for Imazing Mini.

pub const APP_KEY: &str = "Software\\Imazing\\Imazing Mini";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Imazing Mini";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Imazing Mini") },
        RegValue { name: "Version",     value: String::from("v1.8.19") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Imazing Mini") },
        RegValue { name: "Publisher",       value: String::from("Imazing") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Imazing Mini\\uninstall.exe\"") },
    ]
}
