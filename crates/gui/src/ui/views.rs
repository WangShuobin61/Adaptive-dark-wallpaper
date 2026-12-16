use super::*;
#[derive(Clone, Copy)]
struct Palette {
    bg: u32,
    rail: u32,
    card: u32,
    hover: u32,
    stroke: u32,
    text: u32,
    dim: u32,
    accent: u32,
    tint: u32,
    ink: u32,
}
impl Palette {
    fn new(dark: bool) -> Self {
        if dark {
            Self {
                bg: 0x16191f,
                rail: 0x101319,
                card: 0x20252d,
                hover: 0x2c333e,
                stroke: 0x343a45,
                text: 0xf2f5fa,
                dim: 0xa3afbf,
                accent: 0x87dece,
                tint: 0x203f40,
                ink: 0x0b302d,
            }
        } else {
            Self {
                bg: 0xf5f7fa,
                rail: 0xeef1f5,
                card: 0xffffff,
                hover: 0xe7ecf2,
                stroke: 0xdce2ea,
                text: 0x182633,
                dim: 0x586b7d,
                accent: 0x076d62,
                tint: 0xd7eee9,
                ink: 0xffffff,
            }
        }
    }
    fn panel(self) -> Div {
        col()
            .flex_none()
            .bg(rgb(self.card))
            .border_1()
            .border_color(rgb(self.stroke))
            .rounded_lg()
            .px(px(10.))
            .py(px(7.))
            .gap(px(4.))
    }
    fn note(self, t: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(12.))
            .text_color(rgb(self.dim))
            .child(t.into())
    }
    fn field(self, field: &Field, width: f32) -> Div {
        div()
            .flex_none()
            .w(px(width))
            .rounded_md()
            .bg(rgb(self.bg))
            .border_1()
            .border_color(rgb(self.stroke))
            .px(px(5.))
            .overflow_hidden()
            .child(field.clone())
    }
    fn divider(self) -> Div {
        div().h(px(1.)).w_full().bg(rgb(self.stroke))
    }
}
fn row() -> Div {
    div().flex().flex_row().items_center()
}
fn col() -> Div {
    div().flex().flex_col()
}
fn icon(s: &'static str) -> Div {
    div()
        .font_family("Segoe MDL2 Assets")
        .text_size(px(16.))
        .child(s)
}
fn title(s: impl Into<SharedString>) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).child(s.into())
}
fn spacer() -> Div {
    div().flex_1()
}
struct Ui<'a, 'b> {
    s: &'a Settings,
    p: Palette,
    cx: &'a Context<'b, Settings>,
    n: std::cell::Cell<usize>,
}
impl Ui<'_, '_> {
    fn t(&self, cn: &'static str, en: &'static str) -> &'static str {
        self.s.t(cn, en)
    }
    fn clickable(&self, d: Div, a: Cmd) -> Stateful<Div> {
        let i = self.n.get();
        self.n.set(i + 1);
        let p = self.p;
        d.id(("action", i))
            .cursor_pointer()
            .hover(move |v| v.bg(rgb(p.hover)))
            .on_click(self.cx.listener(move |s, _, w, cx| s.perform(a, w, cx)))
    }
    fn btn(&self, label: impl Into<SharedString>, a: Cmd, selected: bool) -> Stateful<Div> {
        let p = self.p;
        self.clickable(
            row()
                .flex_none()
                .justify_center()
                .h(px(27.))
                .px(px(9.))
                .rounded_md()
                .text_size(px(13.))
                .bg(rgb(if selected { p.tint } else { p.card }))
                .border_1()
                .border_color(rgb(if selected { p.accent } else { p.stroke }))
                .text_color(rgb(if selected { p.accent } else { p.text }))
                .child(label.into()),
            a,
        )
    }
    fn toggle(&self, txt: &'static str, v: bool, a: Cmd) -> Stateful<Div> {
        let p = self.p;
        self.clickable(
            row()
                .w_full()
                .justify_between()
                .py(px(2.))
                .rounded_md()
                .child(txt)
                .child(
                    row()
                        .w(px(33.))
                        .h(px(18.))
                        .px(px(4.))
                        .rounded_full()
                        .bg(rgb(if v { p.accent } else { p.stroke }))
                        .when(v, |d| d.justify_end())
                        .child(div().size(px(12.)).rounded_full().bg(rgb(if v {
                            p.ink
                        } else {
                            p.dim
                        }))),
                ),
            a,
        )
    }
    fn tabs(&self) -> Div {
        let p = self.p;
        let mut bar = row()
            .w_full()
            .h(px(39.))
            .flex_none()
            .px(px(9.))
            .bg(rgb(p.rail))
            .border_b_1()
            .border_color(rgb(p.stroke))
            .gap(px(2.));
        for (i, &(cn, en)) in NAV.iter().enumerate() {
            let selected = i == self.s.page;
            let tab = col()
                .flex_1()
                .min_w_0()
                .h_full()
                .justify_end()
                .items_center()
                .gap(px(7.))
                .text_color(rgb(if selected { p.accent } else { p.dim }))
                .when(selected, |d| d.font_weight(FontWeight::SEMIBOLD))
                .child(self.t(cn, en))
                .child(
                    div()
                        .h(px(3.))
                        .w(px(26.))
                        .rounded_full()
                        .when(selected, |d| d.bg(rgb(p.accent))),
                );
            bar = bar.child(self.clickable(tab, Cmd::Nav(i)));
        }
        bar
    }
    fn mode_name(&self, m: Mode) -> &'static str {
        match m {
            Mode::Follow => self.t("跟随系统", "Windows"),
            Mode::Solar => self.t("日出日落", "Sun cycle"),
            Mode::Clock => self.t("定时", "Fixed time"),
            Mode::Manual => self.t("手动", "Manual"),
        }
    }
    fn modes(&self) -> Div {
        let c = &self.s.cfg;
        row().w_full().gap(px(5.)).children(
            [Mode::Follow, Mode::Solar, Mode::Clock, Mode::Manual].map(|m| {
                self.btn(self.mode_name(m), Cmd::Mode(m), c.mode == m)
                    .flex_1()
            }),
        )
    }
    fn home(&self, light: bool) -> Div {
        let p = self.p;
        let c = &self.s.cfg;
        let mut v = col().gap(px(8.)).child(
            row()
                .gap(px(7.))
                .child(icon(if light { "\u{E706}" } else { "\u{E708}" }).text_color(rgb(p.accent)))
                .child(title(if light {
                    self.t("浅色模式", "Light mode")
                } else {
                    self.t("深色模式", "Dark mode")
                }))
                .child(spacer())
                .child(p.note(self.t("切换方式", "Mode")))
                .child(self.btn(format!("{}  ›", self.mode_name(c.mode)), Cmd::Nav(2), false)),
        );
        let mut box1 = p.panel();
        if let Some(on) = self.s.login {
            box1 = box1.child(self.toggle(
                self.t("登录时自动启动完整版", "Start Full at sign-in"),
                on,
                Cmd::Install,
            ));
        } else {
            box1 = box1.child(p.note(self.t("正在读取登录任务…", "Checking startup task…")));
        }
        box1 = box1.child(self.toggle(
            self.t("显示托盘图标", "Show tray icon"),
            c.tray,
            Cmd::Toggle(3),
        ));
        v = v.child(box1);
        if c.mode != Mode::Follow {
            v = v.child(
                p.panel()
                    .child(self.toggle(
                        self.t("切换 Windows 系统主题", "Switch Windows theme"),
                        c.system,
                        Cmd::Toggle(0),
                    ))
                    .child(self.toggle(
                        self.t("切换应用主题", "Switch app theme"),
                        c.apps,
                        Cmd::Toggle(1),
                    ))
                    .child(self.toggle(
                        self.t("同步桌面壁纸", "Sync wallpaper"),
                        c.wallpaper,
                        Cmd::Toggle(2),
                    )),
            );
        } else {
            v = v.child(
                p.panel()
                    .child(
                        row()
                            .gap(px(6.))
                            .child(title(self.t("壁纸方案", "Profile")))
                            .child(spacer())
                            .child(
                                p.note(c.profiles[c.active].name.clone())
                                    .max_w(px(148.))
                                    .truncate(),
                            )
                            .child(self.btn(
                                self.t("选择壁纸  ›", "Pictures  ›"),
                                Cmd::Nav(1),
                                false,
                            )),
                    )
                    .child(p.note(self.t(
                        "跟随 Windows 系统模式，只同步壁纸。",
                        "Follows Windows and changes only the wallpaper.",
                    ))),
            );
        }
        v.child(
            row()
                .gap(px(5.))
                .child(p.note(self.t("界面语言", "Language")))
                .child(spacer())
                .child(self.btn(
                    self.t("自动", "Auto"),
                    Cmd::Language("auto"),
                    c.language == "auto",
                ))
                .child(self.btn("简体中文", Cmd::Language("zh"), c.language == "zh"))
                .child(self.btn("English", Cmd::Language("en"), c.language == "en")),
        )
    }
    fn preview(&self, day: bool) -> Stateful<Div> {
        let p = self.p;
        let c = &self.s.cfg;
        let prof = &c.profiles[c.active];
        let path = if day { &prof.light } else { &prof.dark };
        let image = if let Some(pic) = &self.s.thumbs[day as usize] {
            img(pic.clone())
                .object_fit(ObjectFit::Cover)
                .size_full()
                .rounded_md()
                .into_any_element()
        } else {
            row()
                .size_full()
                .justify_center()
                .child(p.note(self.t("选择图片", "Choose image")))
                .into_any_element()
        };
        let label = if day {
            self.t("浅色", "Light")
        } else {
            self.t("深色", "Dark")
        };
        col()
            .id(("picture", day as usize))
            .min_w_0()
            .flex_1()
            .gap(px(6.))
            .child(
                row()
                    .gap(px(6.))
                    .child(
                        icon(if day { "\u{E706}" } else { "\u{E708}" }).text_color(rgb(if day {
                            0xe4a337
                        } else {
                            0x819ce9
                        })),
                    )
                    .child(title(label))
                    .child(spacer())
                    .child(
                        self.clickable(
                            p.note(self.t("恢复默认", "Reset"))
                                .text_color(rgb(p.accent)),
                            Cmd::ResetPic(day),
                        ),
                    ),
            )
            .child(
                self.clickable(
                    div()
                        .w_full()
                        .h(px(99.))
                        .rounded_md()
                        .overflow_hidden()
                        .bg(rgb(p.rail))
                        .child(image),
                    Cmd::Choose(day),
                ),
            )
            .child(
                row()
                    .gap(px(5.))
                    .child(
                        p.note(
                            path.file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into_owned(),
                        )
                        .truncate()
                        .min_w_0()
                        .flex_1(),
                    )
                    .child(self.btn(self.t("更换", "Choose"), Cmd::Choose(day), false)),
            )
            .on_drop(self.cx.listener(move |s, paths: &ExternalPaths, _, cx| {
                if !s.busy
                    && let Some(path) = paths.0.first()
                {
                    if let Err(e) = s.picture(day, path.clone()) {
                        notice("AutomaticDarkColor", &e);
                    }
                    cx.notify();
                }
            }))
    }
    fn profiles(&self) -> Div {
        let c = &self.s.cfg;
        let p = self.p;
        let count = c.profiles.len();
        let index = c.active;
        let mut controls = row()
            .gap(px(5.))
            .child(title(self.t("方案", "Profile")))
            .child(p.note(format!("{}/{}", index + 1, count)))
            .child(spacer());
        if count > 1 {
            controls = controls
                .child(self.btn("‹", Cmd::Select((index + count - 1) % count), false))
                .child(self.btn("›", Cmd::Select((index + 1) % count), false))
                .child(self.btn(self.t("删除", "Delete"), Cmd::Remove, false));
        }
        controls = controls.child(self.btn(self.t("＋ 新建", "＋ New"), Cmd::Add, false));
        col()
            .gap(px(8.))
            .child(controls)
            .child(
                row()
                    .gap(px(7.))
                    .child(p.field(&self.s.name, 220.))
                    .child(self.btn(self.t("重命名", "Rename"), Cmd::Rename, false)),
            )
            .child(p.divider())
            .child(
                row()
                    .w_full()
                    .gap(px(14.))
                    .child(self.preview(true))
                    .child(self.preview(false)),
            )
            .child(p.note(self.t(
                "点击或拖入图片，支持 JPG、PNG、BMP。",
                "Click or drop a JPG, PNG or BMP file.",
            )))
    }
    fn schedule(&self, light: bool) -> Div {
        let p = self.p;
        let c = &self.s.cfg;
        let now = Local::now();
        let plan = plan(c, now, light);
        let mut v = col().gap(px(8.)).child(self.modes());
        if c.mode == Mode::Follow {
            return v
                .child(
                    p.panel()
                        .child(title(self.t("跟随 Windows", "Follow Windows")))
                        .child(p.note(self.t(
                            "切换系统主题后自动换图，兼容 Light Switch。",
                            "Switch wallpapers when the Windows system theme changes.",
                        ))),
                )
                .child(p.note(self.t(
                    "想独立运行？选择日出日落或定时，无需安装 PowerToys。",
                    "For independent scheduling choose Sun cycle or Fixed time.",
                )))
                .child(
                    row()
                        .gap(px(6.))
                        .child(self.btn(self.t("选择壁纸", "Choose pictures"), Cmd::Nav(1), false))
                        .child(self.btn(self.t("设置位置", "Location"), Cmd::Nav(3), false)),
                );
        }
        if c.mode == Mode::Solar {
            let city = if c.city.is_empty() {
                self.t("选择位置", "Choose location")
            } else {
                c.city.as_str()
            };
            let mut times = p.panel().child(
                row()
                    .child(title(city.to_owned()).max_w(px(226.)).truncate())
                    .child(spacer())
                    .child(self.btn(self.t("位置  ›", "Location  ›"), Cmd::Nav(3), false)),
            );
            for (i, offset) in [c.day_offset, c.night_offset].into_iter().enumerate() {
                let t = if c.city.is_empty() {
                    "—".into()
                } else {
                    plan.today[i]
                        .map(|t| t.format("%H:%M").to_string())
                        .unwrap_or_else(|| self.t("极昼夜", "Polar").into())
                };
                times = times.child(
                    row()
                        .gap(px(6.))
                        .child(if i == 0 {
                            self.t("日出", "Sunrise")
                        } else {
                            self.t("日落", "Sunset")
                        })
                        .child(title(t).text_color(rgb(p.accent)))
                        .child(spacer())
                        .child(self.btn("−5", Cmd::Offset(i == 0, -5), false))
                        .child(p.note(format!("{offset:+} min")).w(px(56.)).text_center())
                        .child(self.btn("+5", Cmd::Offset(i == 0, 5), false))
                        .child(self.btn("↺", Cmd::Offset(i == 0, 0), false)),
                );
            }
            v = v.child(times);
        } else if c.mode == Mode::Clock {
            v = v.child(
                p.panel()
                    .child(
                        row()
                            .gap(px(8.))
                            .child(self.t("浅色", "Light"))
                            .child(p.field(&self.s.day, 82.))
                            .child(spacer())
                            .child(self.t("深色", "Dark"))
                            .child(p.field(&self.s.night, 82.)),
                    )
                    .child(p.note(self.t(
                        "本地时间 · 24 小时制 · 可跨午夜",
                        "Local 24-hour time · Overnight schedules supported",
                    ))),
            );
        }
        if c.mode != Mode::Manual {
            let mut r = row().gap(px(4.)).child(p.note(self.t("覆盖", "Hold")));
            for (mins, cn, en) in [
                (-1, "下次切换", "Next"),
                (30, "30 分", "30m"),
                (60, "1 小时", "1h"),
                (120, "2 小时", "2h"),
                (0, "持续", "Always"),
            ] {
                r = r.child(
                    self.btn(self.t(cn, en), Cmd::Hold(mins), self.s.hold == mins)
                        .flex_1(),
                );
            }
            v = v.child(r)
        }
        let chosen = plan.overridden || c.mode == Mode::Manual;
        v = v.child(
            row()
                .gap(px(6.))
                .child(title(self.t("手动切换", "Manual")))
                .child(spacer())
                .child(self.btn(
                    self.t("浅色", "Light"),
                    Cmd::Manual(true),
                    chosen && c.manual_light,
                ))
                .child(self.btn(
                    self.t("深色", "Dark"),
                    Cmd::Manual(false),
                    chosen && !c.manual_light,
                ))
                .when(c.mode != Mode::Manual, |r| {
                    r.child(self.btn(self.t("恢复计划", "Resume"), Cmd::Resume, false))
                }),
        );
        if self.s.powers && (c.apps || c.system) {
            v = v.child(
                p.note(self.t(
                    "Light Switch 正在运行，建议只启用一个调度程序。",
                    "Light Switch detected. Use only one scheduler.",
                ))
                .text_color(rgb(if p.bg == 0x16191f {
                    0xf2bc69
                } else {
                    0x92600b
                })),
            )
        }
        v
    }
    fn location(&self) -> Div {
        let p = self.p;
        let c = &self.s.cfg;
        let label = if c.city.is_empty() {
            self.t("尚未设置", "Not set")
        } else {
            &c.city
        };
        col()
            .gap(px(8.))
            .child(
                row()
                    .child(title(label.to_owned()).truncate().min_w_0().flex_1())
                    .child(self.btn(self.t("使用系统定位", "Locate me"), Cmd::Locate, false)),
            )
            .child(
                p.panel()
                    .child(
                        row()
                            .gap(px(6.))
                            .child(p.field(&self.s.search, 192.))
                            .child(self.btn(self.t("查找城市", "Find city"), Cmd::Search, false)),
                    )
                    .child(row().gap(px(6.)).children((0..4).map(|i| {
                        let (cn, en, _, _) = cities::CITIES[i];
                        self.btn(self.t(cn, en), Cmd::City(i), false)
                    }))),
            )
            .child(
                p.panel()
                    .child(
                        row()
                            .gap(px(6.))
                            .child(self.t("纬度", "Lat"))
                            .child(p.field(&self.s.lat, 107.))
                            .child(spacer())
                            .child(self.t("经度", "Lon"))
                            .child(p.field(&self.s.lon, 107.)),
                    )
                    .child(
                        row()
                            .child(
                                p.note(self.t("北纬和东经取正值", "North and east are positive")),
                            )
                            .child(spacer())
                            .child(self.btn(
                                self.t("使用坐标", "Use coordinates"),
                                Cmd::Coords,
                                false,
                            )),
                    ),
            )
            .child(p.note(self.t(
                "日出日落在本机计算。可搜索城市全名或输入坐标。",
                "Enter a city name or coordinates. Calculations run locally.",
            )))
            .child(row().child(self.btn(self.t("返回计划  ›", "Schedule  ›"), Cmd::Nav(2), false)))
    }
    fn more(&self, live: State) -> Div {
        let p = self.p;
        let mut v = col()
            .gap(px(8.))
            .child(
                row()
                    .gap(px(8.))
                    .child(title("AutomaticDarkColor"))
                    .child(p.note(format!("v{}", VERSION)))
                    .child(spacer())
                    .child(p.note("Rust · GPUI · MIT")),
            )
            .child(
                p.panel()
                    .child(title(self.t("配置文件", "Configuration")))
                    .child(p.note(config_path().display().to_string()).line_clamp(2))
                    .child(
                        row()
                            .gap(px(6.))
                            .child(self.btn(self.t("打开目录", "Folder"), Cmd::Open, false))
                            .child(self.btn(self.t("导入", "Import"), Cmd::Import, false))
                            .child(self.btn(self.t("导出", "Export"), Cmd::Export, false))
                            .child(self.btn(self.t("撤销修改", "Revert"), Cmd::Revert, false)),
                    ),
            )
            .child(p.note(self.t(
                "仅保存会写入配置。应用会立即启动或更新同步后台。",
                "Save only writes settings. Apply starts or updates the worker.",
            )))
            .child(p.note(self.t(
                "关闭窗口后，已启动的同步后台会继续运行。",
                "Closing the window leaves the worker running.",
            )));
        if live == State::Full {
            v = v.child(row().child(self.btn(
                self.t("停止后台同步", "Stop worker"),
                Cmd::Stop,
                false,
            )))
        }
        v
    }
    fn footer(&self, live: State, light: bool) -> Div {
        let p = self.p;
        let label = match live {
            State::Lite => self.t("极简版运行中", "Lite active"),
            State::Full => self.t("同步中", "Full active"),
            State::Off => self.t("未启动", "Stopped"),
        };
        let when_plan = plan(&self.s.cfg, Local::now(), light);
        let upcoming = if self.s.cfg.mode == Mode::Solar && self.s.cfg.city.is_empty() {
            None
        } else {
            when_plan.next
        };
        let normal = if let Some(t) = upcoming {
            format!(
                "{}  ·  {} {}",
                label,
                self.t("计划", "Next"),
                t.format("%H:%M")
            )
        } else {
            label.into()
        };
        let mut status = if self.s.status.is_empty() {
            normal
        } else {
            self.s.status.clone()
        };
        if live == State::Full
            && let Ok(e) = std::fs::read_to_string(config_path().with_extension("status"))
        {
            status = e
        }
        let caption = if self.s.busy {
            self.t("处理中", "Busy")
        } else {
            self.t("应用", "Apply")
        };
        let apply = row()
            .id("primary")
            .flex_none()
            .cursor_pointer()
            .rounded_md()
            .font_weight(FontWeight::SEMIBOLD)
            .bg(rgb(p.accent))
            .text_color(rgb(p.ink))
            .px(px(17.))
            .h(px(29.))
            .child(caption)
            .hover(|v| v.opacity(0.87))
            .on_click(self.cx.listener(|s, _, w, cx| s.perform(Cmd::Apply, w, cx)));
        row()
            .h(px(49.))
            .px(px(14.))
            .gap(px(8.))
            .w_full()
            .flex_none()
            .border_t_1()
            .border_color(rgb(p.stroke))
            .child(
                div()
                    .flex_none()
                    .size(px(6.))
                    .rounded_full()
                    .bg(rgb(if live == State::Off { p.dim } else { p.accent })),
            )
            .child(p.note(status).min_w_0().flex_1().line_clamp(2))
            .child(self.btn(self.t("仅保存", "Save only"), Cmd::Save, false))
            .child(apply)
    }
}
impl Render for Settings {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.page == 1 {
            self.load_thumbs(w, cx);
        }
        let p = Palette::new(matches!(
            w.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        let light = ThemeKey::open()
            .ok()
            .and_then(|k| k.light())
            .unwrap_or(true);
        let live = state();
        let ui = Ui {
            s: self,
            p,
            cx,
            n: std::cell::Cell::new(0),
        };
        let tabs = ui.tabs();
        let body = match self.page {
            0 => ui.home(light),
            1 => ui.profiles(),
            2 => ui.schedule(light),
            3 => ui.location(),
            _ => ui.more(live),
        };
        col()
            .size_full()
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .text_size(px(13.))
            .line_height(px(19.))
            .font_family(if self.zh() {
                "Microsoft YaHei UI"
            } else {
                "Segoe UI"
            })
            .child(tabs)
            .child(
                div()
                    .id(("scroll", self.page))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(16.))
                    .py(px(13.))
                    .child(body),
            )
            .child(ui.footer(live, light))
    }
}
