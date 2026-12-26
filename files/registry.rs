//! Windows registry read helpers for Glyphs Mini 3 Mac.

pub const APP_KEY: &str = "Software\\Glyphs\\Glyphs Mini 3 Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Glyphs Mini 3 Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Glyphs Mini 3 Mac") },
        RegValue { name: "Version",     value: String::from("v2.5.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Glyphs Mini 3 Mac") },
        RegValue { name: "Publisher",       value: String::from("Glyphs") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Glyphs Mini 3 Mac\\uninstall.exe\"") },
    ]
}
