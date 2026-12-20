use super::game_state::GameState;
use super::input::InputState;
use super::menu::MenuState;
use crate::app::world_access::WorldAccess;
use crate::app::world_transition::{start_playing, stop_playing};
use crate::session::client_session::Session;
use crate::{
    render::graphical_core::{camera::Camera, visibility::compute_and_apply_pool_changes, vulkan_object::VulkanApplication},
    session::{client_session::ConnectionLost, hud::FpsCounter},
};
use shared::protocol::ClientIntent;
use shared::TICK_RATE;
use std::time::Instant;
use winit::{
    event_loop::EventLoopWindowTarget,
    window::{Window, WindowBuilder},
};

pub struct ClientApplication {
    pub client_world: Box<dyn WorldAccess>,
    pub game_state: GameState,
    pub input: InputState,
    pub fps_counter: FpsCounter,
    pub camera: Camera,
    pub last_frame: Instant,
    pub vulkan_application: VulkanApplication,
    pub user_window: Window,
    pub cursor_position: [f32; 2],
    pub minimized: bool,
    pub menu_click: bool,
    pub destroy_application: bool,
}

const MAX_CATCHUP: f32 = 0.25;
const TICK_LENGTH: f32 = 1.0 / TICK_RATE as f32;
const MINKOWKSI_EXPONENT: f32 = 2.0;

impl ClientApplication {
    pub fn new(event_handler: &EventLoopWindowTarget<()>, game_title: &str, client_world: Box<dyn WorldAccess>) -> anyhow::Result<ClientApplication> {
        let user_window = WindowBuilder::new()
            .with_title(game_title)
            .with_inner_size(event_handler.primary_monitor().unwrap().size())
            .build(event_handler)?;

        let vulkan_application = unsafe { VulkanApplication::create_vulkan_application(&user_window) }?;

        let event_info = ClientApplication {
            client_world,
            game_state: GameState::Menu(MenuState::TitleScreen),
            input: InputState::new(),
            fps_counter: FpsCounter::new(),
            camera: Camera::default(),
            last_frame: Instant::now(),
            vulkan_application,
            user_window,
            cursor_position: [0.0; 2],
            minimized: false,
            menu_click: false,
            destroy_application: false,
        };
        Ok(event_info)
    }
}

/// The function that moves the simulation forward each frame.
/// Updates state and then asks for a frame to be drawn.
pub fn update_game_frame(application: &mut ClientApplication) {
    let now = Instant::now();
    let delta_time = (now - application.last_frame).as_secs_f32();
    application.last_frame = now;
    application.fps_counter.tick(delta_time);

    match &mut application.game_state {
        GameState::Menu(menu_state) => {
            if matches!(menu_state, MenuState::Singleplayer) {
                if let Err(error) = start_playing(application) {
                    log::error!("Couldn't enter the world: {error:#}");
                    application.game_state = GameState::Menu(MenuState::TitleScreen);
                }
            }
        }
        GameState::Playing(session) => match session.process_events() {
            Ok(chunk_changes) => {
                let voxel_pool = application.vulkan_application.get_voxel_pool();
                unsafe {
                    compute_and_apply_pool_changes(voxel_pool, &session.world_replica, &chunk_changes);
                }
                application.input.apply_camera_rotation(&mut session.local_player);
                update_physics(session, &application.input, delta_time);
                let player_position = session.local_player.body.world_position();
                let _ = session // If server is gone, we'll already error out of it on the next frame
                    .networking_handle
                    .outgoing
                    .send(ClientIntent::MovePlayer { position: player_position });
                let progress_from_previous_to_current_tick = session.physics_accumulator / TICK_LENGTH;
                application
                    .camera
                    .sync_from_player(&session.local_player, progress_from_previous_to_current_tick);
            }
            Err(ConnectionLost) => {
                stop_playing(application);
            }
        },
    }
    application.user_window.request_redraw();
}

fn update_physics(session: &mut Session, input: &InputState, delta_time: f32) {
    session.physics_accumulator = (session.physics_accumulator + delta_time).min(MAX_CATCHUP);
    while session.physics_accumulator >= TICK_LENGTH {
        session.local_player.store_tick_start_position();
        input.tick_movement(&mut session.local_player, &session.world_replica, TICK_LENGTH, MINKOWKSI_EXPONENT);
        session.physics_accumulator -= TICK_LENGTH
    }
}
