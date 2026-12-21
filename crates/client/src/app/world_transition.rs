use crate::{
    app::{
        event_handling::ClientApplication,
        game_state::GameState,
        menu::MenuState,
        window::{grab_cursor, release_cursor},
    },
    session::client_session::Session,
};

pub(super) fn start_playing(application: &mut ClientApplication) -> anyhow::Result<()> {
    let server_connection = application.client_world.enter_world()?;
    unsafe {
        if let Err(error) = application.vulkan_application.create_gpu_resources() {
            application.client_world.exit_world();
            return Err(error.context("Failed to create GPU resources"));
        };
    }
    let session = Session::new(server_connection.intent_sender, server_connection.event_receiver);
    application.game_state = GameState::Playing(Box::new(session));
    grab_cursor(&application.user_window);
    Ok(())
}

pub(super) fn stop_playing(application: &mut ClientApplication) {
    application.game_state = GameState::Menu(MenuState::TitleScreen);
    application.client_world.exit_world();
    unsafe {
        application.vulkan_application.destroy_gpu_resources();
    }
    release_cursor(&application.user_window);
}
