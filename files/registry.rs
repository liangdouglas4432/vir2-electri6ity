//! Windows registry read helpers for Vir2 Electri6Ity.

pub const APP_KEY: &str = "Software\\Vir2\\Vir2 Electri6Ity";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vir2 Electri6Ity";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vir2 Electri6Ity") },
        RegValue { name: "Version",     value: String::from("v4.2.26") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vir2 Electri6Ity") },
        RegValue { name: "Publisher",       value: String::from("Vir2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vir2 Electri6Ity\\uninstall.exe\"") },
    ]
}
