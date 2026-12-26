//! Windows registry read helpers for Peazip Full 9 9.

pub const APP_KEY: &str = "Software\\Peazip\\Peazip Full 9 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Peazip Full 9 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Peazip Full 9 9") },
        RegValue { name: "Version",     value: String::from("v1.3.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Peazip Full 9 9") },
        RegValue { name: "Publisher",       value: String::from("Peazip") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Peazip Full 9 9\\uninstall.exe\"") },
    ]
}
