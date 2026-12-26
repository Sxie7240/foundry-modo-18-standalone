//! Windows registry read helpers for Foundry Modo 18 Standalone.

pub const APP_KEY: &str = "Software\\Foundry\\Foundry Modo 18 Standalone";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Foundry Modo 18 Standalone";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Foundry Modo 18 Standalone") },
        RegValue { name: "Version",     value: String::from("v4.1.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Foundry Modo 18 Standalone") },
        RegValue { name: "Publisher",       value: String::from("Foundry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Foundry Modo 18 Standalone\\uninstall.exe\"") },
    ]
}
