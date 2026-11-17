//! Windows registry read helpers for Libreoffice Pro 2026.

pub const APP_KEY: &str = "Software\\Libreoffice\\Libreoffice Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Libreoffice Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Libreoffice Pro 2026") },
        RegValue { name: "Version",     value: String::from("v4.6.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Libreoffice Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Libreoffice") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Libreoffice Pro 2026\\uninstall.exe\"") },
    ]
}
