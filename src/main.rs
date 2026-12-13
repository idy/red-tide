mod arcade;
mod audio;
mod bulkhead;
mod client;
mod game;
mod mesh;
mod models;
mod profile;
#[cfg(not(target_os = "emscripten"))]
mod review;
mod scene;
mod ui;
mod world;

use client::{Client, Page};
use game::Game;
use raylib_sys as rl;
use scene::{Cost, Scene};
use ui::Ui;

struct App {
    client: Client,
    scene: Scene,
    ui: Ui,
    preview: Option<Game>,
}
impl App {
    unsafe fn new(lite: bool, hidden: bool) -> Self {
        Self {
            client: Client::new(hidden),
            scene: Scene::new(lite),
            ui: Ui::new(),
            preview: None,
        }
    }
    unsafe fn draw(&mut self) -> Cost {
        let client = &self.client;
        let game = if client.page == Page::Map {
            if self.preview.as_ref().map(|state| state.stage) != Some(client.choice) {
                self.preview = Some(Game::preview(client.choice, true));
            }
            self.preview.as_ref().unwrap()
        } else {
            &client.game
        };
        rl::BeginDrawing();
        rl::ClearBackground(scene::tint(scene::NAVY, 255));
        let cost = self.scene.render(
            game,
            &client.motion,
            client.page == Page::Title,
            client.page == Page::Map,
            client.profile.impact,
        );
        self.ui.render(client);
        cost
    }
    unsafe fn run_frame(&mut self, active: bool) {
        let elapsed = rl::GetFrameTime().clamp(0.001, 0.1);
        self.client.frame(elapsed, active);
        self.draw();
        rl::EndDrawing();
    }
}

#[cfg(not(target_os = "emscripten"))]
fn main() {
    let check = review::Review::from_env();
    let hidden = check.is_some() && !cfg!(feature = "gizlet-os");
    let lite = cfg!(feature = "gizlet-os") || std::env::var_os("RED_TIDE_LITE").is_some();
    let dimensions = std::env::var("RED_TIDE_SIZE")
        .ok()
        .and_then(|size| {
            let (width, height) = size.split_once('x')?;
            Some((width.parse().ok()?, height.parse().ok()?))
        })
        .unwrap_or(if cfg!(feature = "gizlet-os") {
            (0, 0)
        } else {
            (1024, 768)
        });
    unsafe {
        if hidden {
            #[cfg(target_os = "macos")]
            {
                unsafe extern "C" {
                    fn glfwInitHint(hint: i32, value: i32);
                }
                glfwInitHint(0x00051002, 0);
            }
            rl::SetConfigFlags(0x80);
        } else if !cfg!(feature = "gizlet-os") {
            rl::SetConfigFlags(4)
        }
        rl::InitWindow(dimensions.0, dimensions.1, c"Red Tide".as_ptr());
        assert!(rl::IsWindowReady());
        if !cfg!(feature = "gizlet-os") {
            rl::SetWindowMinSize(480, 320)
        }
        let mut app = App::new(lite, check.is_some());
        if let Some(check) = check {
            check.execute(&mut app);
        } else {
            rl::SetTargetFPS(60);
            while !rl::WindowShouldClose() && app.client.running {
                app.run_frame(cfg!(feature = "gizlet-os") || rl::IsWindowFocused());
            }
        }
        drop(app);
        rl::CloseWindow();
    }
}
#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn red_tide_viewport_width() -> i32;
    fn red_tide_viewport_height() -> i32;
    fn red_tide_active() -> i32;
    fn emscripten_set_main_loop_arg(
        callback: unsafe extern "C" fn(*mut std::ffi::c_void),
        data: *mut std::ffi::c_void,
        fps: i32,
        simulate_infinite_loop: i32,
    );
}
#[cfg(target_os = "emscripten")]
unsafe extern "C" fn tick(app: *mut std::ffi::c_void) {
    let (width, height) = (red_tide_viewport_width(), red_tide_viewport_height());
    if width > 0 && height > 0 && (width != rl::GetScreenWidth() || height != rl::GetScreenHeight())
    {
        rl::SetWindowSize(width, height)
    }
    let state = &mut *app.cast::<App>();
    state.run_frame(red_tide_active() != 0);
}
#[cfg(target_os = "emscripten")]
fn main() {
    unsafe {
        let (width, height) = (red_tide_viewport_width(), red_tide_viewport_height());
        rl::InitWindow(width, height, c"Red Tide".as_ptr());
        rl::SetExitKey(0);
        let app = Box::new(App::new(false, false));
        emscripten_set_main_loop_arg(tick, Box::into_raw(app).cast(), 0, 1);
    }
}
