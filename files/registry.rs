//! Windows registry read helpers for Tal Chorus Lx.

pub const APP_KEY: &str = "Software\\Tal\\Tal Chorus Lx";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tal Chorus Lx";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tal Chorus Lx") },
        RegValue { name: "Version",     value: String::from("v1.9.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tal Chorus Lx") },
        RegValue { name: "Publisher",       value: String::from("Tal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tal Chorus Lx\\uninstall.exe\"") },
    ]
}
