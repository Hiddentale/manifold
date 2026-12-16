use super::super::render::graphical_core::ui_pipeline::UiPipeline;

const BUTTON_W: f32 = 300.0;
const BUTTON_H: f32 = 40.0;
const TEXT_SIZE: f32 = 20.0;

const BUTTON_COLOR: [f32; 4] = [0.2, 0.2, 0.3, 0.85];
const BUTTON_HOVER: [f32; 4] = [0.3, 0.3, 0.5, 0.9];
const TEXT_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
pub enum MenuState {
    TitleScreen,
    Singleplayer,
}

/// Draw a button, returns true if clicked.
fn button_clicked(ui: &mut UiPipeline, label: &str, x: f32, y: f32, cursor: [f32; 2], clicked: bool) -> bool {
    let hovered = cursor[0] >= x && cursor[0] <= x + BUTTON_W && cursor[1] >= y && cursor[1] <= y + BUTTON_H;
    let color = if hovered { BUTTON_HOVER } else { BUTTON_COLOR };
    ui.draw_rect(x, y, BUTTON_W, BUTTON_H, color);
    let tw = UiPipeline::text_width(label, TEXT_SIZE);
    let tx = x + (BUTTON_W - tw) / 2.0;
    let ty = y + (BUTTON_H - TEXT_SIZE) / 2.0;
    ui.draw_text(label, tx, ty, TEXT_SIZE, TEXT_COLOR);
    hovered && clicked
}

pub fn draw_menu(ui: &mut UiPipeline, state: &mut MenuState, screen_width: f32, screen_height: f32, cursor: [f32; 2], clicked: bool) {
    const TITLE_SIZE: f32 = 48.0;
    match state {
        MenuState::TitleScreen => {
            let title = "MANIFOLD";
            let text_width = UiPipeline::text_width(title, TITLE_SIZE);
            ui.draw_text(title, (screen_width - text_width) / 2.0, screen_height * 0.2, TITLE_SIZE, TEXT_COLOR);

            let cx = (screen_width - BUTTON_W) / 2.0;
            if button_clicked(ui, "Singleplayer", cx, screen_height * 0.45, cursor, clicked) {
                *state = MenuState::Singleplayer;
            }
            if button_clicked(ui, "Quit", cx, screen_height * 0.65, cursor, clicked) {
                std::process::exit(0);
            }
        }
        MenuState::Singleplayer {} => {}
    }
}
