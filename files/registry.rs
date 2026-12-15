//! Windows registry read helpers for Character Creator 4 Pipeline.

pub const APP_KEY: &str = "Software\\Character\\Character Creator 4 Pipeline";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Character Creator 4 Pipeline";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Character Creator 4 Pipeline") },
        RegValue { name: "Version",     value: String::from("v3.3.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Character Creator 4 Pipeline") },
        RegValue { name: "Publisher",       value: String::from("Character") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Character Creator 4 Pipeline\\uninstall.exe\"") },
    ]
}
