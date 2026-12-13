use crate::{
    client::{Client, Page},
    game::{bloom, bridge, locks, Game, Phase, Power},
    scene::{pt, rect, tint, FIRE, GOLD, ICE, NAVY, PAPER},
};
use glam::{vec2, Vec2};
use raylib_sys as rl;
use std::{ffi::CString, path::PathBuf};

const STAGES: [(&str, &str); 8] = [
    ("失控列车", "RUNAWAY TRAIN"),
    ("沉没都市", "SUNKEN CITY"),
    ("太空电梯", "ORBITAL LIFT"),
    ("霜岭矿场", "FROST QUARRY"),
    ("重力实验室", "GRAVITY LAB"),
    ("熔岩铸造厂", "FOUNDRY"),
    ("云端舰队", "CLOUD FLEET"),
    ("星球意识", "PLANET MIND"),
];
const BOSSES: [(&str, &str); 8] = [
    ("机械百足", "CENTIPEDE"),
    ("深海巨械", "LEVIATHAN"),
    ("环形守卫", "RING WARDEN"),
    ("钻地巨虫", "BURROWER"),
    ("重力双子", "GEMINI"),
    ("熔炉巨人", "KILN TITAN"),
    ("浮空母舰", "SKY CARRIER"),
    ("行星之眼", "PLANET EYE"),
];
const BRIEF: [(&str, &str); 8] = [
    (
        "桥面要断了！冲过栈桥，或走水下通道。",
        "Rush the breaking span or take the river.",
    ),
    (
        "闯入泵站，击破供电节点排水。",
        "Break relay banks to drain the station.",
    ),
    (
        "从落石间向上跳，抢占高处。",
        "Climb the shaft and dodge falling rocks.",
    ),
    (
        "冰原车队逼近，别被挤出轨道！",
        "Make room for the ice convoy.",
    ),
    (
        "切换重力，找到另一侧的开关。",
        "Shift gravity to expose both switches.",
    ),
    (
        "先看喷口，跳过低焰、蹲过高焰。",
        "Read the vents. Jump low, duck high.",
    ),
    (
        "借风换舰，避开下压的机械臂。",
        "Ride the wind past the moving presses.",
    ),
    (
        "击破孵化囊，切断星球的再生。",
        "Rupture the sacs before they hatch.",
    ),
];
const RED: u32 = 0xff5733;
const FAINT: u32 = 0xb8cbd4;
pub struct Ui {
    font: rl::Font,
    display: rl::Font,
    art: rl::Texture2D,
    width: f32,
    height: f32,
    scale: f32,
    zh: bool,
}
impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            rl::UnloadFont(self.font);
            rl::UnloadFont(self.display);
            rl::UnloadTexture(self.art)
        }
    }
}
impl Ui {
    pub unsafe fn new() -> Self {
        let path = std::env::var_os("GIZLET_FONT_DIR")
            .map(|base| PathBuf::from(base).join("GizletSans-Bold.ttf"))
            .filter(|file| file.is_file())
            .unwrap_or_else(|| PathBuf::from("assets/fonts/Tide.ttf"));
        let bytes = CString::new(path.to_string_lossy().as_bytes()).unwrap();
        let mut codes: Vec<_> = (32..=126).collect();
        codes.extend(
            include_str!("../assets/fonts/glyphs.txt")
                .chars()
                .filter(|value| !value.is_ascii())
                .map(|value| value as i32),
        );
        codes.sort_unstable();
        codes.dedup();
        let font = rl::LoadFontEx(bytes.as_ptr(), 44, codes.as_ptr(), codes.len() as i32);
        assert!(
            font.texture.id > 0 && font.glyphCount > 100,
            "Missing UI typeface"
        );
        rl::SetTextureFilter(font.texture, 1);
        let title: Vec<i32> = " ?REDTI赤潮突击队"
            .chars()
            .map(|scalar| scalar as i32)
            .collect();
        let display = rl::LoadFontEx(bytes.as_ptr(), 146, title.as_ptr(), title.len() as i32);
        rl::SetTextureFilter(display.texture, 1);
        let art = rl::LoadTexture(c"assets/intro.png".as_ptr());
        rl::SetTextureFilter(art, 1);
        Self {
            font,
            display,
            art,
            width: 640.,
            height: 480.,
            scale: 1.,
            zh: false,
        }
    }
    fn tr<'a>(&self, zh: &'a str, en: &'a str) -> &'a str {
        if self.zh {
            zh
        } else {
            en
        }
    }
    fn pair(&self, names: (&'static str, &'static str)) -> &'static str {
        self.tr(names.0, names.1)
    }
    fn panel(&self, left: f32, top: f32, width: f32, height: f32, color: u32, alpha: u8) {
        let unit = self.scale;
        unsafe {
            rl::DrawRectangleRec(
                rect(left * unit, top * unit, width * unit, height * unit),
                tint(color, alpha),
            )
        }
    }
    fn stroke(&self, start: Vec2, end: Vec2, weight: f32, color: u32, alpha: u8) {
        unsafe {
            rl::DrawLineEx(
                pt(start * self.scale),
                pt(end * self.scale),
                weight * self.scale,
                tint(color, alpha),
            )
        }
    }
    fn slant(&self, at: Vec2, width: f32, height: f32, cut: f32, color: u32, alpha: u8) {
        let start = (at + Vec2::X * cut) * self.scale;
        let right = start + Vec2::X * width * self.scale;
        let bottom = (at + Vec2::Y * height) * self.scale;
        let end = bottom + Vec2::X * width * self.scale;
        unsafe {
            rl::DrawTriangle(pt(start), pt(bottom), pt(right), tint(color, alpha));
            rl::DrawTriangle(pt(right), pt(bottom), pt(end), tint(color, alpha));
        }
    }
    fn text(&self, text: &str, pos: Vec2, size: f32, max_width: f32, align: f32, color: u32) {
        let label = CString::new(text).unwrap();
        unsafe {
            let font = if size > 84. { self.display } else { self.font };
            let base = size * self.scale;
            let width = rl::MeasureTextEx(font, label.as_ptr(), base, 0.).x.max(1.);
            let fit = (max_width * self.scale / width).min(1.);
            let start = pos * self.scale + vec2(-width * fit * align, (1. - fit) * base * 0.5);
            rl::DrawTextEx(
                font,
                label.as_ptr(),
                pt(start.round()),
                base * fit,
                0.,
                tint(color, 255),
            );
        }
    }
    fn left(&self, text: &str, left: f32, top: f32, size: f32, width: f32, color: u32) {
        self.text(text, vec2(left, top), size, width, 0., color)
    }
    fn center(&self, text: &str, top: f32, size: f32, width: f32, color: u32) {
        self.text(text, vec2(self.width / 2., top), size, width, 0.5, color)
    }
    fn right(&self, text: &str, right: f32, top: f32, size: f32, width: f32, color: u32) {
        self.text(text, vec2(right, top), size, width, 1., color)
    }
    fn footer(&self, help: &str, extra: &str) {
        let top = self.height - 36.;
        self.panel(0., top, self.width, 36., NAVY, 244);
        self.left(help, 21., top + 8., 18., self.width * 0.57, PAPER);
        self.right(
            extra,
            self.width - 21.,
            top + 8.,
            17.,
            self.width * 0.34,
            ICE,
        );
    }
    fn options(&self, items: &[&str], choice: usize, left: f32, top: f32, width: f32, gap: f32) {
        for (index, item) in items.iter().enumerate() {
            let row = top + gap * index as f32;
            let selected = choice == index;
            if selected {
                self.slant(vec2(left - 6., row), width, gap - 4., 9., RED, 255);
                self.slant(vec2(left + width - 4., row), 6., gap - 4., 9., PAPER, 255);
            }
            self.left(
                &format!("{:02}", index + 1),
                left + 10.,
                row + 8.,
                16.,
                26.,
                if selected { NAVY } else { RED },
            );
            self.left(item, left + 43., row + 3., 23., width - 61., PAPER);
        }
    }
    fn title(&self, client: &Client) {
        let height = self.height;
        let size = (self.width * 0.44).min(305.);
        let left = (self.width * 0.056).max(22.);
        let top = (height - 480.) * 0.5;
        self.slant(vec2(-84., 0.), left + size + 65., height, 71., NAVY, 239);
        self.slant(vec2(left + size - 15., 0.), 5., height, 71., RED, 255);
        self.left(
            if client.bonus {
                self.tr("1P    /    30 命模式", "1P    /    30 LIVES")
            } else {
                "1P    /    GIZLET  ARCADE"
            },
            left,
            top + 29.,
            15.,
            size,
            if client.bonus { GOLD } else { ICE },
        );
        let logo = if self.zh {
            ["赤潮", "突击队"]
        } else {
            ["RED", "TIDE"]
        };
        for (index, word) in logo.iter().enumerate() {
            let start = top + 42. + index as f32 * 78.;
            let origin = left + 9. - index as f32 * 9.;
            let color = if index == 0 { RED } else { PAPER };
            for adjust in [0., 2.4] {
                self.left(
                    word,
                    origin + adjust,
                    start,
                    if self.zh { 92. } else { 94. },
                    size - 12.,
                    color,
                );
            }
        }
        for index in 0..3 {
            self.slant(
                vec2(left + size * 0.705 + index as f32 * 13., top + 72.),
                8.,
                51.,
                15.,
                RED,
                255,
            )
        }
        let profile = &client.profile;
        let resume = profile.stage != 0 || profile.checkpoint != 0;
        let items = [
            if resume {
                self.tr("继续作战", "CONTINUE")
            } else {
                self.tr("开始作战", "PLAY")
            },
            self.tr("选择关卡", "STAGES"),
            self.tr("操作指南", "FIELD MANUAL"),
            #[cfg(not(target_os = "emscripten"))]
            self.tr("退出", "EXIT"),
        ];
        self.options(&items, client.cursor, left, top + 235., size - 29., 41.);
        let current = format!(
            "STAGE {:02}   /   {}",
            profile.stage + 1,
            self.pair(STAGES[profile.stage])
        );
        self.left(&current, left, top + 407., 16., size - 26., FAINT);
        self.slant(
            vec2(self.width - 185., height - 83.),
            195.,
            33.,
            8.,
            NAVY,
            238,
        );
        self.right(
            self.tr("01    /    飞行员  岚", "01    /    ACE  LAN"),
            self.width - 17.,
            height - 78.,
            19.,
            151.,
            PAPER,
        );
        self.footer(
            self.tr(
                "方向键  选择      A  确认",
                "D-PAD   SELECT      A   CONFIRM",
            ),
            self.tr("SELECT   EN", "SELECT   中文"),
        );
    }
    fn map(&self, client: &Client) {
        let profile = &client.profile;
        let choice = client.choice;
        let open = choice <= profile.unlocked;
        let height = self.height;
        self.panel(0., 0., self.width, 69., NAVY, 236);
        self.left(
            &format!("MISSION   {:02}  /  08", choice + 1),
            20.,
            9.,
            16.,
            180.,
            RED,
        );
        self.left(
            self.pair(STAGES[choice]),
            20.,
            24.,
            34.,
            self.width * 0.6,
            PAPER,
        );
        self.right(
            self.pair(BOSSES[choice]),
            self.width - 20.,
            25.,
            24.,
            self.width * 0.35,
            GOLD,
        );
        self.panel(0., height - 139., self.width, 104., NAVY, 236);
        self.left(
            self.pair(BRIEF[choice]),
            20.,
            height - 126.,
            20.,
            self.width - 190.,
            PAPER,
        );
        self.right(
            &format!("{:06}  PT", profile.records[choice]),
            self.width - 22.,
            height - 126.,
            19.,
            150.,
            GOLD,
        );
        let width = (self.width - 40.) / 8.;
        for index in 0..8 {
            let unlocked = index <= profile.unlocked;
            let active = index == choice;
            let left = 20. + index as f32 * width;
            self.slant(
                vec2(left, height - 91.),
                width - 7.,
                38.,
                6.,
                if active { RED } else { 0x314057 },
                if unlocked || active { 255 } else { 110 },
            );
            self.text(
                &format!("{:02}", index + 1),
                vec2(left + width * 0.5, height - 86.),
                24.,
                width - 14.,
                0.5,
                if active || unlocked { PAPER } else { 0x8191a6 },
            );
        }
        self.footer(
            if open {
                self.tr(
                    "左右选择      A  从本关开头出发",
                    "LEFT / RIGHT    A  PLAY STAGE",
                )
            } else {
                self.tr("先完成前一关", "CLEAR THE PREVIOUS STAGE")
            },
            self.tr("Y 路线演示   X 首领   B 返回", "Y TOUR   X BOSS   B BACK"),
        );
    }

    fn manual(&self) {
        let left = (self.width - 570.) / 2.;
        let top = (self.height - 480.) * 0.5;
        self.panel(0., 0., self.width, self.height, NAVY, 240);
        self.left(
            self.tr("飞行员手册", "FIELD MANUAL"),
            left,
            top + 28.,
            36.,
            480.,
            PAPER,
        );
        let items = [
            (
                "D-PAD  /  LS",
                "前进、后退、左右横移",
                "Move forward, back and sideways",
            ),
            (
                "RS  /  L1  R2",
                "环顾四周，或向左和向右转身",
                "Look around, or turn left and right",
            ),
            (
                "R1",
                "按住连射，击破飞行货舱并接住强化",
                "Fire and burst the flying supply pod",
            ),
            (
                "S  /  M  /  L",
                "五路散射、疾速连发、贯穿光束",
                "Five-way, rapid fire, piercing beam",
            ),
            (
                "A",
                "跳过低波，从边缘起跳落到圆环",
                "Jump low waves and leap to the ring",
            ),
            (
                "B  /  L2",
                "按住下蹲，避开高波",
                "Hold to duck under high pulses",
            ),
            (
                "Y",
                "对准目标或下一个落点",
                "Face a target or the next landing",
            ),
            (
                "X",
                "切换自动前进，跳跃仍由你控制",
                "Toggle auto-run. Time your jumps",
            ),
            (
                "START",
                "暂停、重试、设置声音和震动",
                "Pause, retry, change sound and impact",
            ),
            (
                "1P",
                "三条命，用完后可从检查点重试",
                "Three lives, then retry the checkpoint",
            ),
        ];
        for (index, (key, zh, en)) in items.iter().enumerate() {
            let row = top + 80. + index as f32 * 35.;
            self.panel(left, row + 29., 568., 1., FAINT, 58);
            self.left(key, left + 2., row, 19., 145., ICE);
            self.left(self.tr(zh, en), left + 165., row, 19., 405., PAPER);
        }
        self.footer(
            self.tr("A  /  B   返回", "A  /  B   BACK"),
            self.tr("SELECT   EN", "SELECT   中文"),
        );
    }
    fn pause(&self, client: &Client) {
        let left = self.width * 0.5 - 163.;
        let top = self.height * 0.5 - 188.;
        self.panel(0., 0., self.width, self.height, NAVY, 145);
        self.panel(left - 28., top, 382., 376., NAVY, 246);
        self.panel(left - 28., top, 382., 5., RED, 255);
        self.left(self.tr("暂停", "PAUSED"), left, top + 16., 40., 170., PAPER);
        self.right(
            &format!("STAGE {:02}", client.game.stage + 1),
            left + 320.,
            top + 30.,
            18.,
            115.,
            GOLD,
        );
        let sound = if client.profile.sound {
            self.tr("声音    开", "AUDIO      ON")
        } else {
            self.tr("声音    关", "AUDIO      OFF")
        };
        let impact = if client.profile.impact {
            self.tr("震动与晃动    开", "IMPACT     ON")
        } else {
            self.tr("震动与晃动    关", "IMPACT     OFF")
        };
        let items = [
            self.tr("继续", "RESUME"),
            self.tr("从检查点重试", "RETRY CHECKPOINT"),
            self.tr("操作指南", "FIELD MANUAL"),
            sound,
            impact,
            self.tr("回到标题", "RETURN TO TITLE"),
        ];
        self.options(&items, client.cursor, left, top + 78., 316., 42.);
        self.left(
            self.tr(
                "B  继续     SELECT  切换语言",
                "B  RESUME     SELECT  LANGUAGE",
            ),
            left,
            top + 339.,
            16.,
            320.,
            FAINT,
        );
    }
    fn result(&self, client: &Client) {
        let game = &client.game;
        let win = game.phase == Phase::Clear;
        let last = win && game.stage == 7;
        let top = self.height * 0.5 - 109.;
        self.panel(0., 0., self.width, self.height, NAVY, 126);
        self.slant(vec2(-45., top), self.width + 56., 221., 46., NAVY, 236);
        self.center(
            &format!(
                "STAGE  {:02}    /    {}",
                game.stage + 1,
                self.pair(STAGES[game.stage])
            ),
            top + 20.,
            21.,
            460.,
            if win { ICE } else { RED },
        );
        let label = if last {
            self.tr("赤潮退去", "TIDE BROKEN")
        } else if win {
            self.tr("任务完成", "STAGE CLEAR")
        } else {
            self.tr("信号中断", "SIGNAL LOST")
        };
        self.center(label, top + 51., 56., self.width - 64., PAPER);
        self.center(
            &format!(
                "{:06} PT     /     {} {}     /     {:02}:{:02}",
                game.score,
                game.kills,
                self.tr("击破", "DOWN"),
                game.time as u32 / 60,
                game.time as u32 % 60
            ),
            top + 127.,
            23.,
            520.,
            GOLD,
        );
        let note = if last {
            self.tr(
                "岚，收到你的信号了。欢迎回家！",
                "Signal received, Lan. Welcome home!",
            )
        } else if win {
            self.pair(BRIEF[game.stage + 1])
        } else {
            self.tr(
                "从最近的检查点出发，留意弹幕高度。",
                "Retry from the checkpoint. Watch pulse height.",
            )
        };
        self.center(note, top + 174., 18., self.width - 42., PAPER);
        self.footer(
            if last {
                self.tr("A   返回标题", "A   TITLE")
            } else if win {
                self.tr("A   下一关", "A   NEXT STAGE")
            } else {
                self.tr("A   重试", "A   RETRY")
            },
            self.tr("B   标题", "B   TITLE"),
        );
    }
    pub unsafe fn render(&mut self, client: &Client) {
        let width = rl::GetScreenWidth() as f32;
        let height = rl::GetScreenHeight() as f32;
        self.scale = (width / 640.).min(height / 480.).max(0.1);
        self.width = width / self.scale;
        self.height = height / self.scale;
        self.zh = client.profile.zh;
        match client.page {
            Page::Title => {
                if client.panel_time < 1.5 && client.cursor == 0 {
                    let travel = 1.05 - client.panel_time * 0.033;
                    let fit = (width / self.art.width as f32).min(height / self.art.height as f32)
                        * travel;
                    let wide = self.art.width as f32 * fit;
                    let tall = self.art.height as f32 * fit;
                    self.panel(0., 0., self.width, self.height, NAVY, 255);
                    rl::DrawTexturePro(
                        self.art,
                        rect(0., 0., self.art.width as f32, self.art.height as f32),
                        rect((width - wide) * 0.5, (height - tall) * 0.5, wide, tall),
                        pt(Vec2::ZERO),
                        0.,
                        tint(0xffffff, 255),
                    );
                    self.panel(
                        0.,
                        0.,
                        self.width,
                        self.height,
                        NAVY,
                        ((client.panel_time - 1.25) * 980.).clamp(0., 255.) as u8,
                    );
                } else {
                    self.title(client)
                }
            }
            Page::Map => self.map(client),
            Page::Controls => self.manual(),
            Page::Pause => self.pause(client),
            Page::Result => self.result(client),
            Page::Demo | Page::Play if client.game.leaving() => {
                let age = client.game.phase_time;
                self.panel(0., 0., self.width, 39., NAVY, 255);
                self.panel(0., self.height - 52., self.width, 52., NAVY, 255);
                self.left("08   /   RED TIDE", 18., 9., 18., 240., GOLD);
                self.right(
                    if client.page == Page::Demo {
                        self.tr("B   返回", "B   BACK")
                    } else {
                        self.tr("A   跳过", "A   SKIP")
                    },
                    self.width - 18.,
                    9.,
                    18.,
                    180.,
                    PAPER,
                );
                let line = if age < 3.6 {
                    self.tr(
                        "岚，收到信号了。抓紧，准备升空！",
                        "Signal locked, Lan. Hold on for liftoff!",
                    )
                } else {
                    self.tr(
                        "已脱离引力范围。我们回家。",
                        "Clear of the gravity well. Let's go home.",
                    )
                };
                self.center(line, self.height - 38., 21., self.width - 34., PAPER);
            }
            Page::Play => self.hud(client),
            Page::Demo => {
                self.hud(client);
                self.slant(vec2(self.width * 0.5 - 96., 11.), 185., 33., 9., GOLD, 254);
                self.center(
                    self.tr("关卡演示   B 返回", "DEMO    B  BACK"),
                    17.,
                    18.,
                    160.,
                    NAVY,
                )
            }
        }
    }

    fn life(&self, left: f32, top: f32, active: bool) {
        let faded = 0x35445c;
        for (across, down, wide, high, color) in [
            (2., 0., 6., 1., PAPER),
            (1., 1., 8., 2., PAPER),
            (0., 3., 10., 3., RED),
            (2., 3., 7., 3., NAVY),
            (3., 3., 5., 1., ICE),
            (6., 4., 2., 1., 0x158aa8),
            (2., 6., 6., 1., PAPER),
            (3., 7., 4., 1., RED),
            (0., 7., 2., 1., RED),
        ] {
            self.panel(
                left + across * 2.,
                top + down * 2.,
                wide * 2.,
                high * 2.,
                if active { color } else { faded },
                255,
            );
        }
    }
    fn power_name(&self, power: Power) -> &'static str {
        match power {
            Power::Spread => self.tr("五路散射", "SPREAD"),
            Power::Rapid => self.tr("疾速连发", "RAPID"),
            Power::Laser => self.tr("贯穿光束", "LASER"),
        }
    }
    fn power_hud(&self, client: &Client) {
        let player = client.game.player;
        let top = self.height - 58.;
        let left = self.width - 162.;
        self.slant(vec2(left, top), 174., 44., 12., NAVY, 237);
        let active = player.spread > 0.;
        let color = if active { player.power.color() } else { PAPER };
        let symbol = if active {
            match player.power {
                Power::Spread => "S",
                Power::Rapid => "M",
                Power::Laser => "L",
            }
        } else {
            "P"
        };
        self.slant(vec2(left + 14., top + 6.), 34., 32., 6., color, 255);
        self.text(symbol, vec2(left + 34., top + 5.), 28., 22., 0.5, NAVY);
        if active {
            self.left(
                self.power_name(player.power),
                left + 64.,
                top + 3.,
                19.,
                90.,
                color,
            );
            self.panel(left + 64., top + 29., 82., 6., 0x39425b, 255);
            self.panel(
                left + 64.,
                top + 29.,
                82. * (player.spread / 7.).min(1.),
                6.,
                color,
                255,
            );
        } else {
            self.left(
                self.tr("R1  连射", "R1  FIRE"),
                left + 63.,
                top + 11.,
                20.,
                87.,
                PAPER,
            );
        }
    }
    fn objective(&self, game: &Game) {
        if game.phase != Phase::Run {
            return;
        }
        let count = |kind| game.drones.iter().filter(|unit| unit.kind == kind).count();
        let (name, value, unit) = match game.stage {
            0 if game.bridge.swimming => (
                self.tr("水道", "RIVER"),
                game.player.pos.distance(game.goal).round() as usize,
                "m",
            ),
            0 if game.bridge.elapsed.is_some() => {
                let Some(span) = bridge::span(game.deck) else {
                    return;
                };
                let elapsed = game.bridge.elapsed.unwrap_or(0.);
                let remaining = (0..bridge::PANELS)
                    .filter(|panel| span.breaks(*panel) > elapsed)
                    .count();
                (self.tr("剩余桥面", "SPANS"), remaining, "")
            }
            1 if locks::chamber(game.deck) && game.locked => {
                (self.tr("电闸", "RELAYS"), count(locks::RELAY), "")
            }
            2 => (
                self.tr("高度", "HEIGHT"),
                game.player.pos.y.round() as usize,
                "m",
            ),
            3 if game.convoy.ploughs.iter().any(Option::is_some) => (
                self.tr("雪铲", "PLOUGHS"),
                game.convoy
                    .ploughs
                    .iter()
                    .flatten()
                    .filter(|blade| !blade.passed)
                    .count(),
                "",
            ),
            4 if locks::chamber(game.deck) && game.locked => (
                self.tr("开关", "LOCKS"),
                game.locks.health.iter().filter(|hp| **hp > 0).count(),
                "",
            ),
            5 if !game.climb.jets.is_empty() => (
                self.tr("前方火幕", "VENTS"),
                game.climb
                    .jets
                    .iter()
                    .filter(|jet| jet.pos.z < game.player.pos.z)
                    .count(),
                "",
            ),
            6 if !game.locked => (
                self.tr("顺风", "TAILWIND"),
                (-game.wind.z).round() as usize,
                "m/s",
            ),
            7 if game.locked => (self.tr("虫巢", "NESTS"), count(bloom::BULB), ""),
            _ => return,
        };
        let ready = value == 0 && !matches!(game.stage, 0 | 2 | 6);
        self.slant(vec2(self.width * 0.5 - 89., 12.), 170., 32., 8., NAVY, 228);
        self.center(
            &format!("{name}   {value:02}{unit}"),
            17.,
            19.,
            151.,
            if ready { ICE } else { GOLD },
        );
    }
    fn hud(&self, client: &Client) {
        let game = &client.game;
        let pilot = &game.player;
        let motion = &client.motion;
        let width = self.width;
        let height = self.height;
        let middle = vec2(width, height) * 0.5;
        if client.page == Page::Play {
            self.objective(game);
        }
        if motion.hurt > 0. {
            let alpha = (motion.hurt * 420.) as u8;
            for sign in [0., 1.] {
                self.panel(sign * (width - 10.), 0., 10., height, FIRE, alpha);
                self.panel(0., sign * (height - 10.), width, 10., FIRE, alpha);
            }
        }
        self.slant(vec2(-10., 12.), 216., 36., 11., NAVY, 235);
        self.left("1P", 13., 18., 20., 30., GOLD);
        let bars = pilot.hp.clamp(0, 100) as f32 / 10.;
        for index in 0..10 {
            let left = 51. + index as f32 * 14.;
            self.slant(vec2(left, 22.), 11., 16., 4., 0x364057, 255);
            let fill = (bars - index as f32).clamp(0., 1.);
            if fill > 0. {
                self.slant(
                    vec2(left, 22.),
                    11. * fill,
                    16.,
                    4.,
                    if bars > 3. { ICE } else { FIRE },
                    255,
                )
            }
        }
        self.slant(vec2(-10., 49.), 112., 24., 8., NAVY, 232);
        if client.bonus && client.page == Page::Play {
            self.life(13., 53., true);
            self.left(&format!("x {:02}", client.lives), 46., 50., 18., 51., GOLD);
        } else {
            for index in 0..3 {
                self.life(13. + index as f32 * 28., 53., index < client.lives);
            }
        }
        self.slant(vec2(width - 186., 12.), 200., 36., 11., NAVY, 235);
        self.left("SCORE", width - 166., 22., 15., 54., GOLD);
        self.right(
            &format!("{:06}", game.score),
            width - 14.,
            14.,
            26.,
            97.,
            PAPER,
        );
        if game.combo > 1 {
            self.slant(vec2(width - 130., 49.), 141., 24., 8., NAVY, 229);
            self.right(
                &format!("{}  COMBO", game.combo),
                width - 15.,
                50.,
                18.,
                101.,
                GOLD,
            );
        }
        let kick = if client.profile.impact {
            motion.recoil * 4.
        } else {
            0.
        };
        for direction in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            let inner = middle + direction * (6. + kick);
            let outer = inner + direction * 8.;
            self.stroke(inner, outer, 4., NAVY, 224);
            self.stroke(inner, outer, 2., PAPER, 255);
            if motion.hit > 0. {
                let diagonal = direction + direction.perp();
                self.stroke(
                    middle + diagonal * 8.,
                    middle + diagonal * (13. + motion.hit * 28.),
                    3.,
                    GOLD,
                    252,
                );
            }
        }
        self.panel(middle.x - 1.5, middle.y - 1.5, 3., 3., PAPER, 240);
        let bottom = height - 58.;
        let title_visible = game.phase == Phase::Run && game.time < 1.55 && game.deck == 0;
        if !title_visible {
            self.slant(vec2(-16., bottom), 267., 44., 12., NAVY, 236);
            if let Some(boss) = game.boss {
                self.left(
                    self.pair(BOSSES[game.stage]),
                    15.,
                    bottom + 2.,
                    20.,
                    165.,
                    PAPER,
                );
                let shield = game.shielded();
                self.right(
                    if shield {
                        self.tr("护盾", "GUARD")
                    } else {
                        "BOSS"
                    },
                    234.,
                    bottom + 4.,
                    17.,
                    57.,
                    if shield { ICE } else { RED },
                );
                self.panel(14., bottom + 28., 218., 8., 0x343f55, 255);
                self.panel(
                    14.,
                    bottom + 28.,
                    218. * (boss.hp as f32 / boss.max_hp as f32).clamp(0., 1.),
                    8.,
                    if shield { ICE } else { FIRE },
                    255,
                );
            } else {
                self.left(
                    &format!("{:02}    {}", game.stage + 1, self.pair(STAGES[game.stage])),
                    14.,
                    bottom + 2.,
                    20.,
                    214.,
                    PAPER,
                );
                self.panel(14., bottom + 28., 218., 6., 0x343f55, 255);
                self.panel(
                    14.,
                    bottom + 28.,
                    218. * game.progress.max(0.012),
                    6.,
                    ICE,
                    255,
                );
                for index in 1..4 {
                    self.panel(14. + index as f32 * 54.5, bottom + 26., 3., 10., PAPER, 254)
                }
            }
        }
        self.power_hud(client);
        if client.auto_run {
            self.slant(vec2(104., 49.), 63., 24., 8., NAVY, 225);
            self.left("AUTO", 116., 52., 16., 44., GOLD)
        }
        let wave = game
            .waves
            .iter()
            .filter(|wave| wave.eta > 0.)
            .min_by(|first, second| first.eta.total_cmp(&second.eta));
        if game.phase == Phase::Dead && client.lives > 1 {
            self.center_badge(self.tr("重新空降", "DROPPING IN"), GOLD);
        } else if let Some(wave) = wave {
            let urgent = wave.eta < 0.62;
            self.slant(
                vec2(middle.x - 93., 69.),
                181.,
                33.,
                9.,
                if urgent { GOLD } else { NAVY },
                240,
            );
            self.center(
                if wave.high {
                    self.tr("B   蹲下", "B   DUCK")
                } else {
                    self.tr("A   跳跃", "A   JUMP")
                },
                72.,
                23.,
                164.,
                if urgent { NAVY } else { PAPER },
            );
        } else if game.phase == Phase::Rise {
            self.center_badge(self.pair(BOSSES[game.stage]), GOLD);
        } else if let Some(danger) = game.stripes.iter().find(|stripe| {
            let delta = stripe.center - pilot.pos;
            stripe.eta > 0.
                && delta.x.abs() < stripe.width * 0.5
                && delta.z.abs() < stripe.depth * 0.5
        }) {
            let prompt = if danger.depth < danger.width {
                self.tr("前后避让", "STEP BACK OR FORWARD")
            } else {
                self.tr("横移避开红线", "STRAFE OUT")
            };
            self.center_badge(prompt, GOLD);
        } else if let Some(hint) = game.hint() {
            self.center_badge(self.pair(hint), if game.shielded() { GOLD } else { ICE });
        } else if motion.restored > 0. {
            self.center_badge(self.tr("复活   ·   短暂无敌", "BACK IN  /  SHIELD"), ICE);
        } else if motion.checkpoint > 0. {
            self.center_badge(self.tr("检查点已保存", "CHECKPOINT SAVED"), ICE);
        } else if motion.supply > 0. && !game.pickups.is_empty() {
            self.center_badge(self.tr("接住强化", "CATCH IT!"), game.pickup_power.color());
        } else if motion.picked > 0. && pilot.spread > 0. {
            self.center_badge(self.power_name(pilot.power), pilot.power.color());
        } else if game.drones.iter().any(|unit| unit.kind == 4) {
            self.center_badge(self.tr("击破闸门核心", "BREAK THE LOCK"), GOLD);
        } else if game.plate {
            self.center_badge(self.tr("踩亮金色圆环", "FIND THE GOLD PAD"), GOLD);
        } else if game.phase == Phase::Run && !game.locked && pilot.grounded {
            self.center_badge(self.tr("前进 + A   跳向圆环", "FORWARD + A    LEAP"), ICE);
        } else if let Some(flight) = game.courier {
            self.center_badge(
                self.tr("R1  击破货舱", "R1  POP THE POD"),
                flight.power.color(),
            );
        } else if game.time < 3.5 && game.deck == 0 {
            self.center_badge(
                self.tr("Y  索敌     R1  连射", "Y  TARGET     R1  FIRE"),
                PAPER,
            );
        }
        if title_visible {
            let row = height - 58.;
            let offset = (0.19 - game.time).max(0.) * 1300.;
            self.slant(vec2(-12. - offset, row), 326., 40., 12., NAVY, 236);
            self.slant(vec2(2. - offset, row), 110., 40., 12., RED, 255);
            self.left(
                &format!("STAGE {:02}", game.stage + 1),
                18. - offset,
                row + 7.,
                21.,
                88.,
                PAPER,
            );
            self.left(
                self.pair(STAGES[game.stage]),
                132. - offset,
                row + 4.,
                25.,
                172.,
                PAPER,
            );
        } else if game.phase == Phase::Run && game.time < 4.5 && game.deck == 0 {
            let row = height - 98.;
            self.slant(vec2(-10., row), 368., 29., 10., NAVY, 218);
            self.left(self.tr("岚", "LAN"), 12., row + 4., 16., 39., GOLD);
            self.left(
                if game.stage == 0 && pilot.spread > 0. {
                    self.tr(
                        "保持速度，断桥就在前面！",
                        "Keep moving! The bridge is going!",
                    )
                } else {
                    self.pair(BRIEF[game.stage])
                },
                56.,
                row + 4.,
                17.,
                290.,
                PAPER,
            );
        }
        let delta = if let Some(boss) = game.boss.filter(|boss| boss.exposed) {
            boss.pos - pilot.pos
        } else if game.locked && !game.drones.is_empty() {
            game.drones[0].pos - pilot.pos
        } else {
            game.goal - pilot.pos
        };
        let relative = delta.x.atan2(-delta.z) - pilot.yaw;
        if relative.cos() < 0.66 && delta.length() > 1. {
            let sign = if relative.sin() > 0. { 1. } else { -1. };
            let end = middle + Vec2::X * (width * 0.5 - 15.) * sign;
            for side in [-1., 1.] {
                self.stroke(end, end + vec2(-15. * sign, side * 13.), 6., GOLD, 255);
            }
            self.text("Y", end - vec2(sign * 28., 11.), 21., 30., 0.5, PAPER);
        }
    }
    fn center_badge(&self, text: &str, color: u32) {
        self.slant(vec2(self.width * 0.5 - 112., 64.), 216., 32., 8., NAVY, 221);
        self.center(text, 68., 20., 204., color);
    }
}
