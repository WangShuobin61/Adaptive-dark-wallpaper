use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Follow,
    Clock,
    Solar,
    Manual,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub light: PathBuf,
    pub dark: PathBuf,
}
impl Default for Profile {
    fn default() -> Self {
        let [dark, light] = adc_core::defaults();
        Self {
            name: "Windows".into(),
            light,
            dark,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub version: u8,
    pub language: String,
    pub mode: Mode,
    pub system: bool,
    pub apps: bool,
    pub wallpaper: bool,
    pub tray: bool,
    pub manual_light: bool,
    pub hold_until: Option<i64>,
    pub day_time: u16,
    pub night_time: u16,
    pub latitude: f64,
    pub longitude: f64,
    pub city: String,
    pub day_offset: i16,
    pub night_offset: i16,
    pub active: usize,
    pub profiles: Vec<Profile>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            language: "auto".into(),
            mode: Mode::Follow,
            system: true,
            apps: true,
            wallpaper: true,
            tray: false,
            manual_light: true,
            hold_until: None,
            day_time: 420,
            night_time: 1140,
            latitude: 0.,
            longitude: 0.,
            city: String::new(),
            day_offset: 0,
            night_offset: 0,
            active: 0,
            profiles: vec![Profile::default()],
        }
    }
}
pub fn config_path() -> PathBuf {
    let dir = env::current_exe().unwrap().parent().unwrap().to_owned();
    if dir.join("portable.flag").exists() {
        dir.join("config.toml")
    } else {
        PathBuf::from(env::var_os("LOCALAPPDATA").unwrap_or_else(|| dir.into_os_string()))
            .join(r"AutomaticDarkColor\config.toml")
    }
}
pub fn store(path: &Path, data: &str) -> Result<(), String> {
    let parent = path.parent().ok_or("Missing parent directory")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let tmp = parent.join(format!(
        "adc-{}-{}.tmp",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
    ));
    let result = (|| -> std::io::Result<()> {
        let mut f = fs::File::create_new(&tmp)?;
        f.write_all(data.as_bytes())?;
        f.sync_all()?;
        drop(f);
        if unsafe {
            MoveFileExW(
                adc_core::wide(&tmp).as_ptr(),
                adc_core::wide(path).as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        } == 0
        {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(|e| e.to_string())
}
impl Config {
    pub fn check(&self) -> Result<(), String> {
        if self
            .hold_until
            .is_some_and(|t| !(0..=253402300799).contains(&t))
        {
            return Err("Invalid override deadline / 覆盖截止时间无效".into());
        }
        if self.version != 1 || !matches!(self.language.as_str(), "zh" | "en" | "auto") {
            return Err("Unsupported format / 配置版本或语言不支持".into());
        }
        if self.active >= self.profiles.len() || self.profiles.len() > 50 {
            return Err("Invalid profile / 方案无效".into());
        }
        if self.day_time >= 1440
            || self.night_time >= 1440
            || (self.mode == Mode::Clock && self.day_time == self.night_time)
        {
            return Err("Choose two distinct times / 两个时间不能相同".into());
        }
        if !(-90.0..=90.).contains(&self.latitude)
            || !(-180.0..=180.).contains(&self.longitude)
            || !(-180..=180).contains(&self.day_offset)
            || !(-180..=180).contains(&self.night_offset)
        {
            return Err("Invalid location or offset / 坐标或偏移量无效".into());
        }
        if self.mode == Mode::Solar && self.city.trim().is_empty() {
            return Err("Choose a location / 请先选择位置".into());
        }
        if self.mode == Mode::Follow && !self.wallpaper
            || !self.system && !self.apps && !self.wallpaper
        {
            return Err("Select a target / 至少选择一项，跟随模式需要启用壁纸".into());
        }
        for p in &self.profiles {
            if p.name.trim().is_empty() || p.name.chars().count() > 60 {
                return Err("Invalid profile name / 方案名称无效".into());
            }
            for f in [&p.light, &p.dark] {
                if !f.is_absolute() || f.as_os_str().as_encoded_bytes().contains(&0) {
                    return Err("Expected absolute image path / 请指定图片绝对路径".into());
                }
            }
        }
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let c: Self =
            toml::from_str(data.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        c.check()?;
        Ok(c)
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.check()?;
        store(
            path,
            &toml::to_string_pretty(self).map_err(|e| e.to_string())?,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let path = std::env::temp_dir().join(format!("adc-config-{}.toml", std::process::id()));
        let mut c = Config::default();
        c.profiles[0].name = "工作🌙".into();
        c.save(&path).unwrap();
        assert_eq!(c, Config::load(&path).unwrap());
        c.active = 42;
        assert!(c.save(&path).is_err());
        assert_eq!(Config::load(&path).unwrap().active, 0);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn checks() {
        let mut c = Config {
            mode: Mode::Solar,
            ..Default::default()
        };
        assert!(c.check().is_err());
        c.city = "Custom".into();
        c.latitude = f64::NAN;
        assert!(c.check().is_err());
        c.latitude = 25.;
        c.mode = Mode::Clock;
        c.day_time = c.night_time;
        assert!(c.check().is_err());
    }
}
