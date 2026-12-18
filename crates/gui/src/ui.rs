use super::{input::TextInput, platform::*};
use adc_core::{STOP, ThemeKey, notice, signal};
use adc_engine::*;
use chrono::Local;
use gpui::{Window, prelude::*, *};
use std::path::PathBuf;
mod cities;
mod motion;
mod views;

const PAGE_SIZE: usize = 5;

fn visible(len: usize, active: usize, page: usize) -> impl Iterator<Item = usize> {
    std::iter::once(active)
        .chain((0..len).filter(move |i| *i != active))
        .skip(page * PAGE_SIZE)
        .take(PAGE_SIZE)
}

type Field = Entity<TextInput>;
const NAV: [(&str, &str); 5] = [
    ("常规", "General"),
    ("壁纸", "Pictures"),
    ("计划", "Schedule"),
    ("位置", "Location"),
    ("关于", "About"),
];
#[derive(Clone, Copy)]
enum Cmd {
    Nav(usize),
    Turn(usize),
    Link(&'static str),
    Doc(&'static str),
    Choose(bool),
    ResetPic(bool),
    Mode(Mode),
    Toggle(usize),
    Language(&'static str),
    Select(usize),
    Add,
    Remove,
    Rename,
    Locate,
    Search,
    Coords,
    City(usize),
    Offset(bool, i16),
    Hold(i64),
    Manual(bool),
    Resume,
    Save,
    Apply,
    Stop,
    Install,
    Open,
    Import,
    Export,
    Revert,
}
pub struct Settings {
    cfg: Config,
    page: usize,
    busy: bool,
    status: String,
    login: Option<bool>,
    powers: bool,
    day: Field,
    night: Field,
    lat: Field,
    lon: Field,
    search: Field,
    name: Field,
    hold: i64,
    invalid: bool,
    motion: motion::Motion,
    sheet: usize,
    thumbs: std::collections::HashMap<PathBuf, Option<std::sync::Arc<RenderImage>>>,
    previewed: Option<Vec<PathBuf>>,
    loading: Option<Task<()>>,
}
fn hhmm(m: u16) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}
fn parse_time(t: &str) -> Option<u16> {
    let (h, m) = t.trim().split_once([':', '：'])?;
    let h = h.parse::<u16>().ok()?;
    let m = m.parse::<u16>().ok()?;
    if h >= 24 || m >= 60 {
        return None;
    }
    Some(h * 60 + m)
}
impl Settings {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let path = config_path();
        let mut invalid = false;
        let cfg = if path.exists() {
            Config::load(&path).unwrap_or_else(|e| {
                invalid = true;
                notice("Config / 配置读取失败", &e);
                Config::default()
            })
        } else {
            Config::default()
        };
        let p = &cfg.profiles[cfg.active];
        let hold = if cfg.hold_until == Some(0) { 0 } else { -1 };
        let owner = cx.weak_entity();
        w.on_window_should_close(cx, move |_, cx| {
            // Do not exit between stopping the Lite task and starting the new worker.
            owner.upgrade().is_none_or(|s| !s.read(cx).busy)
        });
        let s = Self {
            day: TextInput::new(cx, hhmm(cfg.day_time), "07:00"),
            night: TextInput::new(cx, hhmm(cfg.night_time), "19:00"),
            lat: TextInput::new(cx, format!("{:.4}", cfg.latitude), "±90"),
            lon: TextInput::new(cx, format!("{:.4}", cfg.longitude), "±180"),
            search: TextInput::new(cx, String::new(), "Shanghai / 上海"),
            name: TextInput::new(cx, p.name.clone(), "Name"),
            cfg,
            page: 0,
            busy: false,
            status: String::new(),
            login: None,
            powers: has_powertoys(),
            hold,
            invalid,
            motion: Default::default(),
            sheet: 0,
            thumbs: Default::default(),
            loading: None,
            previewed: None,
        };
        cx.observe_window_appearance(w, |_, _, cx| cx.notify())
            .detach();
        cx.observe_window_activation(w, |this, w, cx| {
            if w.is_window_active() {
                this.powers = has_powertoys();
                cx.notify();
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async { task("query") }).await;
            let _ = this.update(cx, |s, cx| {
                match result {
                    Ok(v) => s.login = Some(v),
                    Err(e) => s.status = e.lines().next().unwrap_or("").into(),
                };
                cx.notify()
            });
        })
        .detach();
        s
    }

    fn load_thumbs(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let mut paths = Vec::new();
        for i in visible(self.cfg.profiles.len(), self.cfg.active, self.sheet) {
            let p = &self.cfg.profiles[i];
            for path in [&p.light, &p.dark] {
                if !paths.contains(path) {
                    paths.push(path.clone());
                }
            }
        }
        if self.previewed.as_ref() == Some(&paths) {
            return;
        }
        self.thumbs.retain(|path, pic| {
            if self.previewed.is_some() && paths.contains(path) {
                return true;
            }
            if let Some(old) = pic.take() {
                cx.drop_image(old, Some(w));
            }
            false
        });
        self.previewed = Some(paths.clone());
        paths.retain(|path| !self.thumbs.contains_key(path));
        self.loading = Some(cx.spawn(async move |this, cx| {
            for path in paths {
                let (path, preview) = cx
                    .background_spawn(async move {
                        let pic = thumbnail(&path);
                        (path, pic)
                    })
                    .await;
                if this
                    .update(cx, |s, cx| {
                        s.thumbs.insert(path, preview);
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }
    fn zh(&self) -> bool {
        match self.cfg.language.as_str() {
            "zh" => true,
            "en" => false,
            _ => locale_zh(),
        }
    }
    fn t<'a>(&self, cn: &'a str, en: &'a str) -> &'a str {
        if self.zh() { cn } else { en }
    }
    fn text(f: &Field, cx: &App) -> String {
        f.read(cx).content.trim().to_owned()
    }
    fn set(f: &Field, value: String, w: &Window, cx: &mut Context<Self>) {
        f.update(cx, |i, cx| i.set(value, w, cx));
    }
    fn refresh(&self, w: &Window, cx: &mut Context<Self>) {
        Self::set(&self.day, hhmm(self.cfg.day_time), w, cx);
        Self::set(&self.night, hhmm(self.cfg.night_time), w, cx);
        Self::set(&self.lat, format!("{:.4}", self.cfg.latitude), w, cx);
        Self::set(&self.lon, format!("{:.4}", self.cfg.longitude), w, cx);
        Self::set(
            &self.name,
            self.cfg.profiles[self.cfg.active].name.clone(),
            w,
            cx,
        );
    }
    fn set_location(
        &mut self,
        name: String,
        lat: f64,
        lon: f64,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        self.cfg.city = name;
        self.cfg.latitude = lat;
        self.cfg.longitude = lon;
        Self::set(&self.lat, format!("{lat:.4}"), w, cx);
        Self::set(&self.lon, format!("{lon:.4}"), w, cx);
        self.cfg.hold_until = None;
    }
    fn collect(&mut self, cx: &App) -> Result<(), String> {
        if self.cfg.mode == Mode::Clock {
            let err = "HH:MM · 00:00 – 23:59";
            self.cfg.day_time = parse_time(&Self::text(&self.day, cx)).ok_or(err)?;
            self.cfg.night_time = parse_time(&Self::text(&self.night, cx)).ok_or(err)?;
        }
        if self.cfg.mode == Mode::Solar {
            let (lat, lon) = self.coords(cx)?;
            if (lat - self.cfg.latitude).abs() > 0.00006
                || (lon - self.cfg.longitude).abs() > 0.00006
            {
                self.cfg.latitude = lat;
                self.cfg.longitude = lon;
                self.cfg.city = self.t("自定义坐标", "Coordinates").into();
            }
        }
        self.cfg.check()
    }
    fn coords(&self, cx: &App) -> Result<(f64, f64), String> {
        let msg = "Latitude ±90°  /  Longitude ±180°";
        let lat = Self::text(&self.lat, cx).parse::<f64>().map_err(|_| msg)?;
        let lon = Self::text(&self.lon, cx).parse::<f64>().map_err(|_| msg)?;
        if !(-90.0..=90.).contains(&lat) || !(-180.0..=180.).contains(&lon) {
            return Err(msg.into());
        }
        Ok((lat, lon))
    }
    fn picture(&mut self, day: bool, path: PathBuf) -> Result<(), String> {
        self.previewed = None;
        image_ok(&path)?;
        let p = &mut self.cfg.profiles[self.cfg.active];
        if day {
            p.light = path
        } else {
            p.dark = path
        }
        Ok(())
    }
    fn perform(&mut self, a: Cmd, w: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.status = String::new();
        if let Err(e) = self.act(a, w, cx) {
            notice("AutomaticDarkColor", &e);
        } else {
            if matches!(
                a,
                Cmd::Select(_) | Cmd::Add | Cmd::Remove | Cmd::Nav(1) | Cmd::Import | Cmd::Revert
            ) {
                self.sheet = 0;
            }
            self.animate(a, w, cx);
        }
        cx.notify()
    }
    fn act(&mut self, a: Cmd, w: &mut Window, cx: &mut Context<Self>) -> Result<(), String> {
        use Cmd::*;
        let idx = self.cfg.active;
        match a {
            Nav(n) => self.page = n,
            Turn(n) => self.sheet = n.min((self.cfg.profiles.len() - 1) / PAGE_SIZE),
            Link(url) => cx.open_url(url),
            Doc(name) => {
                let path = std::env::current_exe()
                    .map_err(|e| e.to_string())?
                    .with_file_name(name);
                if !path.is_file() {
                    return Err(format!("{} {name}", self.t("缺少文件", "File missing")));
                }
                let editor = PathBuf::from(std::env::var_os("SystemRoot").ok_or("SystemRoot")?)
                    .join("System32")
                    .join("notepad.exe");
                std::process::Command::new(editor)
                    .arg(path)
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            Language(v) => self.cfg.language = v.into(),
            Mode(mode) => {
                self.cfg.mode = mode;
                self.cfg.hold_until = None;
                if mode == adc_engine::Mode::Follow {
                    self.cfg.wallpaper = true
                }
            }
            Choose(day) => {
                if let Some(p) = rfd::FileDialog::new()
                    .add_filter("Wallpaper", &["jpg", "jpeg", "png", "bmp"])
                    .pick_file()
                {
                    self.picture(day, p)?
                }
            }
            ResetPic(day) => self.picture(day, adc_core::defaults()[day as usize].clone())?,
            Toggle(i) => {
                let c = &mut self.cfg;
                let b = match i {
                    0 => &mut c.system,
                    1 => &mut c.apps,
                    2 => &mut c.wallpaper,
                    _ => &mut c.tray,
                };
                *b = !*b;
            }
            Select(i) => {
                self.cfg.active = i;
                Self::set(&self.name, self.cfg.profiles[i].name.clone(), w, cx);
            }
            Add => {
                if self.cfg.profiles.len() >= 50 {
                    return Err("50 profiles maximum".into());
                }
                let mut p = self.cfg.profiles[idx].clone();
                p.name = format!(
                    "{} {}",
                    self.t("方案", "Profile"),
                    self.cfg.profiles.len() + 1
                );
                self.cfg.active = self.cfg.profiles.len();
                Self::set(&self.name, p.name.clone(), w, cx);
                self.cfg.profiles.push(p);
            }
            Remove => {
                if self.cfg.profiles.len() > 1
                    && ask(self.t(
                        "删除此方案？图片会保留。",
                        "Delete this profile? Your images will be kept.",
                    ))
                {
                    self.cfg.profiles.remove(idx);
                    self.cfg.active = idx.saturating_sub(1);
                    Self::set(
                        &self.name,
                        self.cfg.profiles[self.cfg.active].name.clone(),
                        w,
                        cx,
                    );
                }
            }
            Rename => {
                let name = Self::text(&self.name, cx);
                if name.is_empty() || name.chars().count() > 60 {
                    return Err("1–60 characters / 请输入 1 至 60 个字符".into());
                }
                self.cfg.profiles[idx].name = name;
            }
            Offset(day, d) => {
                let n = if day {
                    &mut self.cfg.day_offset
                } else {
                    &mut self.cfg.night_offset
                };
                *n = if d == 0 { 0 } else { (*n + d).clamp(-180, 180) };
                self.cfg.hold_until = None;
            }
            Coords => {
                let (lat, lon) = self.coords(cx)?;
                self.set_location(self.t("自定义坐标", "Coordinates").into(), lat, lon, w, cx);
            }
            City(i) => {
                let (cn, en, lat, lon) = cities::CITIES[i];
                self.set_location(self.t(cn, en).into(), lat, lon, w, cx);
            }
            Search => {
                let q = Self::text(&self.search, cx).to_lowercase();
                let i = cities::CITIES
                    .iter()
                    .position(|(cn, en, _, _)| {
                        !q.is_empty() && (*cn == q.trim_end_matches('市') || en.to_lowercase() == q)
                    })
                    .ok_or_else(|| {
                        self.t(
                            "未收录该城市，可直接输入经纬度。",
                            "City not listed. Enter coordinates instead.",
                        )
                        .to_owned()
                    })?;
                self.act(City(i), w, cx)?;
            }
            Locate => {
                self.busy = true;
                self.status = self.t("正在请求系统定位…", "Requesting location…").into();
                cx.spawn_in(w, async move |this, cx| {
                    let result = locate().await;
                    let _ = this.update_in(cx, |s, w, cx| {
                        s.busy = false;
                        match result {
                            Ok((lat, lon)) => {
                                s.set_location(s.t("系统定位", "Windows").into(), lat, lon, w, cx);
                                s.status = s.t("已获取坐标", "Located").into();
                            }
                            Err(_) => s.status = s
                                .t(
                                    "定位不可用，请检查权限或手动输入",
                                    "Location unavailable. Check permissions or enter coordinates.",
                                )
                                .into(),
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
            Hold(d) => {
                self.hold = d;
                if self
                    .cfg
                    .hold_until
                    .is_some_and(|t| t == 0 || t > Local::now().timestamp())
                {
                    self.act(Manual(self.cfg.manual_light), w, cx)?;
                }
            }
            Manual(light) => {
                self.collect(cx)?;
                self.cfg.manual_light = light;
                let now = Local::now();
                self.cfg.hold_until = if self.cfg.mode == adc_engine::Mode::Manual {
                    None
                } else if self.hold < 0 {
                    Some(
                        plan(&self.cfg, now, true)
                            .scheduled_next
                            .unwrap_or_else(|| tomorrow(now))
                            .timestamp(),
                    )
                } else if self.hold == 0 {
                    Some(0)
                } else {
                    Some(now.timestamp() + self.hold * 60)
                };
                self.status = self
                    .t("已选择模式，点击应用生效", "Mode selected. Apply to start.")
                    .into();
            }
            Resume => self.cfg.hold_until = None,
            Save | Apply => {
                self.collect(cx)?;
                if self.invalid
                    && !ask(self.t(
                        "已有配置无法读取。备份并覆盖？",
                        "Back up and replace the unreadable configuration?",
                    ))
                {
                    return Ok(());
                }
                let apply_now = matches!(a, Apply);
                let lite = state() == State::Lite;
                if apply_now && lite && !ask(self.t("当前极简版会暂停，本次登录改由完整版同步。原计划任务参数和下次登录行为保持不变。继续吗？","Pause Lite and start Full for this session? The Lite logon task remains unchanged.")){return Ok(())}
                if apply_now && self.powers && self.cfg.mode!=adc_engine::Mode::Follow && (self.cfg.system||self.cfg.apps) && !ask(self.t("检测到 PowerToys Light Switch 进程。同时调度可能冲突，建议先关闭其中一个。仍然应用吗？","Light Switch is running. Two schedules may conflict. Apply anyway?")){return Ok(())}
                let cfg = self.cfg.clone();
                self.busy = true;
                self.status = self.t("正在保存…", "Saving…").into();
                cx.spawn(async move |this, cx| {
                    let result = cx
                        .background_spawn(async move {
                            if apply_now {
                                apply(&cfg, lite)
                            } else {
                                let file = config_path();
                                if let Ok(data) = std::fs::read_to_string(&file) {
                                    store(&file.with_extension("toml.bak"), &data)?;
                                }
                                cfg.save(&file)
                            }
                        })
                        .await;
                    let _ = this.update(cx, |s, cx| {
                        s.busy = false;
                        s.status.clear();
                        match result {
                            Ok(()) => {
                                s.invalid = false;
                                s.status = if apply_now {
                                    s.t("已应用", "Applied")
                                } else {
                                    s.t(
                                        "已保存，未切换后台",
                                        "Saved without changing the running worker",
                                    )
                                }
                                .into();
                            }
                            Err(e) => notice("AutomaticDarkColor", &e),
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
            Stop => {
                if signal(STOP, true) {
                    self.status = self.t("正在停止后台", "Stopping worker").into();
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(450))
                            .await;
                        let _ = this.update(cx, |s, cx| {
                            s.status.clear();
                            cx.notify()
                        });
                    })
                    .detach();
                }
            }
            Install => {
                let enable = !self
                    .login
                    .ok_or("Task Scheduler unavailable / 无法读取任务计划")?;
                let msg = if enable {
                    self.t("启用完整版登录任务？现有极简版登录任务将暂停，取消完整版自启时恢复。","Start Full at login? This disables the Lite logon task until you remove Full auto-start.")
                } else {
                    self.t(
                        "取消完整版登录启动？之前暂停的极简版任务会重新启用。",
                        "Remove Full auto-start and restore any Lite task it disabled?",
                    )
                };
                if !ask(msg) {
                    return Ok(());
                }
                if enable && Config::load(&config_path()).is_err() {
                    return Err(self
                        .t("请先保存配置", "Save the configuration first")
                        .into());
                }
                self.busy = true;
                cx.spawn(async move |this, cx| {
                    let result = cx
                        .background_spawn(async move {
                            task(if enable { "install" } else { "remove" })?;
                            task("query")
                        })
                        .await;
                    let _ = this.update(cx, |s, cx| {
                        s.busy = false;
                        match result {
                            Ok(v) => s.login = Some(v),
                            Err(e) => notice("Task Scheduler", &e),
                        }
                        cx.notify()
                    });
                })
                .detach();
            }
            Open => open_dir(),
            Import => {
                if let Some(p) = rfd::FileDialog::new()
                    .add_filter("TOML", &["toml"])
                    .pick_file()
                {
                    self.cfg = Config::load(&p)?;
                    self.refresh(w, cx);
                    self.status = self.t("已导入，尚未保存", "Imported, not saved").into();
                }
            }
            Export => {
                self.collect(cx)?;
                if let Some(p) = rfd::FileDialog::new()
                    .set_file_name("AutomaticDarkColor.toml")
                    .add_filter("TOML", &["toml"])
                    .save_file()
                {
                    self.cfg.save(&p)?;
                }
            }
            Revert => {
                self.cfg = if config_path().exists() {
                    Config::load(&config_path())?
                } else {
                    Config::default()
                };
                self.refresh(w, cx);
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::parse_time;
    #[test]
    fn pagination() {
        for n in 1..=50_usize {
            for active in 0..n {
                let rows: Vec<_> = (0..n.div_ceil(super::PAGE_SIZE))
                    .flat_map(|page| super::visible(n, active, page))
                    .collect();
                assert_eq!(rows[0], active);
                assert!(
                    rows[1..]
                        .iter()
                        .copied()
                        .eq((0..n).filter(|&i| i != active))
                );
                assert_eq!(super::visible(n, active, 0).count(), n.min(5));
            }
        }
    }
    #[test]
    fn time_input() {
        assert_eq!(parse_time("7:30"), Some(450));
        assert_eq!(parse_time("24:00"), None);
        assert_eq!(parse_time("07：61"), None);
    }
}
