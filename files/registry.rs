//! Windows registry read helpers for Gaussian 16.

pub const APP_KEY: &str = "Software\\Gaussian\\Gaussian 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gaussian 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gaussian 16") },
        RegValue { name: "Version",     value: String::from("v1.1.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gaussian 16") },
        RegValue { name: "Publisher",       value: String::from("Gaussian") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gaussian 16\\uninstall.exe\"") },
    ]
}
