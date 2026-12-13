use raylib_sys as rl;
fn main() {
    unsafe {
        rl::SetConfigFlags(4);
        rl::InitWindow(960, 720, c"Red Tide".as_ptr());
        rl::SetTargetFPS(60);
        while !rl::WindowShouldClose() {
            rl::BeginDrawing();
            rl::ClearBackground(rl::Color {
                r: 18,
                g: 25,
                b: 42,
                a: 255,
            });
            rl::DrawText(
                c"RED TIDE".as_ptr(),
                rl::GetScreenWidth() / 2 - 110,
                rl::GetScreenHeight() / 2 - 24,
                48,
                rl::Color {
                    r: 239,
                    g: 70,
                    b: 42,
                    a: 255,
                },
            );
            rl::EndDrawing();
        }
        rl::CloseWindow();
    }
}
