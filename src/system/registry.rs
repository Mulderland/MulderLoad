#[cfg(not(target_os = "windows"))]
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[allow(dead_code)]
#[derive(Debug)]
pub enum RegistryData {
    String(String),       // REG_SZ
    ExpandString(String), // REG_EXPAND_SZ
    Dword(u32),           // REG_DWORD
    Qword(u64),           // REG_QWORD
}

pub struct Registry {
    #[cfg(not(target_os = "windows"))]
    wine_path: PathBuf,

    #[cfg(not(target_os = "windows"))]
    wine_prefix: PathBuf,
}

impl Registry {
    #[cfg(not(target_os = "windows"))]
    pub fn new(wine_path: &Path, wine_prefix: &Path) -> Self {
        Self { wine_path: wine_path.to_path_buf(), wine_prefix: wine_prefix.to_path_buf() }
    }

    #[cfg(target_os = "windows")]
    pub fn new() -> Self {
        Self {}
    }

    fn exec(&self, args: &[&str]) -> Result<Output, std::io::Error> {
        #[cfg(not(target_os = "windows"))]
        let output =
            Command::new(&self.wine_path).env("WINEPREFIX", &self.wine_prefix).arg("reg").args(args).output()?;

        #[cfg(target_os = "windows")]
        let output = Command::new("reg.exe").args(args).output()?;

        Ok(output)
    }

    fn check_output(output: Output) -> Result<(), String> {
        if !output.status.success() {
            return Err(format!("Registry command failed: {}", String::from_utf8_lossy(&output.stderr)));
        }

        Ok(())
    }

    pub fn add(&self, key: &str, name: &str, data: &RegistryData) -> Result<(), String> {
        let (reg_type, value) = match data {
            RegistryData::String(v) => ("REG_SZ", v.clone()),
            RegistryData::ExpandString(v) => ("REG_EXPAND_SZ", v.clone()),
            RegistryData::Dword(v) => ("REG_DWORD", v.to_string()),
            RegistryData::Qword(v) => ("REG_QWORD", v.to_string()),
        };

        let output =
            self.exec(&["add", key, "/v", name, "/t", reg_type, "/d", &value, "/f"]).map_err(|e| e.to_string())?;

        Self::check_output(output)
    }

    pub fn delete_value(&self, key: &str, name: &str) -> Result<(), String> {
        let output = self.exec(&["delete", key, "/v", name, "/f"]).map_err(|e| e.to_string())?;

        Self::check_output(output)
    }

    pub fn delete_key(&self, key: &str) -> Result<(), String> {
        let output = self.exec(&["delete", key, "/f"]).map_err(|e| e.to_string())?;

        Self::check_output(output)
    }

    fn parse_value(stdout: &str) -> Result<Option<RegistryData>, String> {
        let lines: Vec<&str> = stdout.lines().filter(|line| !line.trim().is_empty()).collect();

        if lines.len() != 2 {
            return Err(format!("Unexpected registry query output: {}", stdout));
        }

        let mut parts = lines[1].split_whitespace();
        let _name = parts.next().ok_or("Missing registry value name")?;
        let reg_type = parts.next().ok_or("Missing registry value type")?;
        let value = parts.collect::<Vec<_>>().join(" ");

        let data = match reg_type {
            "REG_SZ" => RegistryData::String(value),
            "REG_EXPAND_SZ" => RegistryData::ExpandString(value),
            "REG_DWORD" => {
                RegistryData::Dword(u32::from_str_radix(value.trim_start_matches("0x"), 16).map_err(|e| e.to_string())?)
            }
            "REG_QWORD" => {
                RegistryData::Qword(u64::from_str_radix(value.trim_start_matches("0x"), 16).map_err(|e| e.to_string())?)
            }
            _ => return Err(format!("Unsupported registry type: {}", reg_type)),
        };

        Ok(Some(data))
    }

    pub fn query_value(&self, key: &str, name: &str) -> Result<Option<RegistryData>, String> {
        let output = self.exec(&["query", key, "/v", name]).map_err(|e| e.to_string())?;

        if !output.status.success() {
            return Ok(None);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);

        Self::parse_value(&stdout)
    }
}
