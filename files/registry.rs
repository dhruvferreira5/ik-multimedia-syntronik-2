//! Windows registry read helpers for Ik Multimedia Syntronik 2.

pub const APP_KEY: &str = "Software\\Ik\\Ik Multimedia Syntronik 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ik Multimedia Syntronik 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ik Multimedia Syntronik 2") },
        RegValue { name: "Version",     value: String::from("v1.4.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ik Multimedia Syntronik 2") },
        RegValue { name: "Publisher",       value: String::from("Ik") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ik Multimedia Syntronik 2\\uninstall.exe\"") },
    ]
}
