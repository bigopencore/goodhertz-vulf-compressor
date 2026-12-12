//! Windows registry read helpers for Goodhertz Vulf Compressor.

pub const APP_KEY: &str = "Software\\Goodhertz\\Goodhertz Vulf Compressor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Goodhertz Vulf Compressor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Goodhertz Vulf Compressor") },
        RegValue { name: "Version",     value: String::from("v1.9.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Goodhertz Vulf Compressor") },
        RegValue { name: "Publisher",       value: String::from("Goodhertz") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Goodhertz Vulf Compressor\\uninstall.exe\"") },
    ]
}
