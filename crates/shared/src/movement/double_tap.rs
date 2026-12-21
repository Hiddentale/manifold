const TOTAL_TICKS_PER_DOUBLETAP_WINDOW: u32 = 21;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoubleTapWindow {
    held_last_tick: bool,
    ticks_left_for_second_tap: u32,
}

impl DoubleTapWindow {
    pub fn update_held(&mut self, held: bool) -> bool {
        self.ticks_left_for_second_tap = self.ticks_left_for_second_tap.saturating_sub(1);
        let newly_pressed = held && !self.held_last_tick;
        self.held_last_tick = held;
        newly_pressed
    }

    pub fn update_press(&mut self) -> bool {
        if self.ticks_left_for_second_tap > 0 {
            return true;
        }
        self.ticks_left_for_second_tap = TOTAL_TICKS_PER_DOUBLETAP_WINDOW;
        false
    }

    pub fn close(&mut self) {
        self.ticks_left_for_second_tap = 0;
    }
}
