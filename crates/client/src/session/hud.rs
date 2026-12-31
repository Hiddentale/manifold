use crate::{
    render::graphical_core::{
        camera::{Camera, EyeMatrices},
        ui_pipeline::UiPipeline,
        vulkan_object::VulkanApplication,
    },
    session::client_session::Session,
};
use winit::window::Window;

/// Length and thickness must both be even or both be odd, otherwise rounding shifts the bars off each other's center.
const CROSSHAIR_LENGTH: f32 = 20.0;
const CROSSHAIR_THICKNESS: f32 = 2.0;
const CROSSHAIR_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

const TOOLBAR_SCALE: f32 = 6.0;
const TOOLBAR_TINT: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

pub struct FpsCounter {
    frames: u32,
    elapsed: f32,
    display_fps: u32,
}

impl FpsCounter {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            frames: 0,
            elapsed: 0.0,
            display_fps: 0,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.frames += 1;
        self.elapsed += dt;
        if self.elapsed >= 0.5 {
            self.display_fps = (self.frames as f32 / self.elapsed) as u32;
            self.frames = 0;
            self.elapsed = 0.0;
        }
    }

    fn display(&self) -> String {
        format!("{} fps", self.display_fps)
    }
}

pub fn draw_ui(
    session: &mut Session,
    camera: &Camera,
    fps_counter: &FpsCounter,
    application: &mut VulkanApplication,
    user_window: &Window,
    eyes: EyeMatrices,
) -> anyhow::Result<()> {
    application.ui.begin_frame();
    application.ui.draw_text(&fps_counter.display(), 4.0, 4.0, 16.0, [1.0, 1.0, 1.0, 0.8]);
    let pos_text = format!(
        "pos=({:.1},{:.1},{:.1})",
        session.local_player.body.x, session.local_player.body.y, session.local_player.body.z
    );
    application.ui.draw_text(&pos_text, 4.0, 22.0, 14.0, [1.0, 1.0, 1.0, 0.8]);
    let extent = application.swapchain_extent();
    draw_crosshair(&mut application.ui, extent.width as f32, extent.height as f32);
    draw_toolbar(&mut application.ui, extent.width as f32, extent.height as f32);
    unsafe { application.render_frame(user_window, camera, &eyes) }
}

fn draw_crosshair(ui: &mut UiPipeline, screen_width: f32, screen_height: f32) {
    ui.draw_rect(
        compute_centered_start(screen_width, CROSSHAIR_LENGTH),
        compute_centered_start(screen_height, CROSSHAIR_THICKNESS),
        CROSSHAIR_LENGTH,
        CROSSHAIR_THICKNESS,
        CROSSHAIR_COLOR,
    );
    ui.draw_rect(
        compute_centered_start(screen_width, CROSSHAIR_THICKNESS),
        compute_centered_start(screen_height, CROSSHAIR_LENGTH),
        CROSSHAIR_THICKNESS,
        CROSSHAIR_LENGTH,
        CROSSHAIR_COLOR,
    );
}

fn draw_toolbar(ui: &mut UiPipeline, screen_width: f32, screen_height: f32) {
    let [texture_width, texture_height] = ui.toolbar_size();
    let width = texture_width * TOOLBAR_SCALE;
    let height = texture_height * TOOLBAR_SCALE;
    ui.draw_image(
        compute_centered_start(screen_width, width),
        screen_height - height,
        width,
        height,
        TOOLBAR_TINT,
    );
}

/// Rounded to a whole pixel, so both edges of a bar stay sharp.
fn compute_centered_start(screen_size: f32, size: f32) -> f32 {
    ((screen_size - size) / 2.0).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_screen_size_leaves_equal_space_on_both_sides() {
        assert_eq!(compute_centered_start(1920.0, 20.0), 950.0);
    }

    #[test]
    fn odd_screen_size_starts_on_whole_pixel() {
        assert_eq!(compute_centered_start(1081.0, 2.0), 539.0);
    }
}
