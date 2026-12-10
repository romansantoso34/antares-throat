//! Windows registry read helpers for Antares Throat.

pub const APP_KEY: &str = "Software\\Antares\\Antares Throat";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Antares Throat";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Antares Throat") },
        RegValue { name: "Version",     value: String::from("v4.9.28") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Antares Throat") },
        RegValue { name: "Publisher",       value: String::from("Antares") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Antares Throat\\uninstall.exe\"") },
    ]
}
