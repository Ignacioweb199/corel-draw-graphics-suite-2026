//! Windows registry read helpers for Corel Draw Graphics Suite 2026.

pub const APP_KEY: &str = "Software\\Corel\\Corel Draw Graphics Suite 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Corel Draw Graphics Suite 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Corel Draw Graphics Suite 2026") },
        RegValue { name: "Version",     value: String::from("v3.2.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Corel Draw Graphics Suite 2026") },
        RegValue { name: "Publisher",       value: String::from("Corel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Corel Draw Graphics Suite 2026\\uninstall.exe\"") },
    ]
}
