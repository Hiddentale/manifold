use crate::local_world::LocalWorld;
use anyhow::Result;
use client::app::event_handling::{update_game_frame, ClientApplication};
use client::app::window::{handle_device_event, handle_window_event, release_cursor};
use winit::{event::Event, event_loop::EventLoop};
mod local_world;

const APPLICATION_NAME: &str = "Manifold";

fn main() -> Result<()> {
    initialize_error_handler();
    let event_handler = EventLoop::new()?;
    let client_world = LocalWorld::new();
    let mut client_application = ClientApplication::new(&event_handler, APPLICATION_NAME, Box::new(client_world))?;
    release_cursor(&client_application.user_window);
    event_handler
        .run(move |event, current_window| match event {
            Event::WindowEvent { event, .. } => {
                handle_window_event(event, &mut client_application, current_window);
            }
            Event::DeviceEvent { event, .. } => {
                handle_device_event(event, &mut client_application);
            }
            Event::AboutToWait => {
                update_game_frame(&mut client_application);
            }
            Event::LoopExiting => {
                client_application.client_world.exit_world();
            }
            _ => (),
        })
        .expect("Main function crashed!");
    Ok(())
}

fn initialize_error_handler() {
    pretty_env_logger::init();
}
