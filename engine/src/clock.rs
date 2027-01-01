//! Turns elapsed time into a number of game updates.

use std::time::Duration;

const UPDATES_PER_SECOND: u32 = 60;

/// Simulated time between two updates, in seconds. Multiply a speed by it to get a movement.
pub const UPDATE_SECONDS: f32 = 1.0 / UPDATES_PER_SECOND as f32;

const UPDATE_DURATION: Duration = Duration::from_nanos(1_000_000_000 / UPDATES_PER_SECOND as u64);

/// After a long freeze, any delay beyond this is dropped, so that the game does not leap forward.
const MAX_CATCH_UP: Duration = Duration::from_millis(100);

/// Keeps track of the time that has not been simulated yet.
#[derive(Default)]
pub struct Clock {
    pending: Duration,
}

impl Clock {
    /// Returns how many updates to run now. Time too short for an update is kept for later.
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        self.pending = (self.pending + elapsed).min(MAX_CATCH_UP);

        let mut updates = 0;
        while self.pending >= UPDATE_DURATION {
            self.pending -= UPDATE_DURATION;
            updates += 1;
        }
        updates
    }

    /// Returns where the image falls between the last two updates, from 0 to 1.
    pub fn interpolation(&self) -> f32 {
        self.pending.div_duration_f32(UPDATE_DURATION)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the clock for ten seconds and returns the total number of updates.
    fn updates_in_ten_seconds(images_per_second: u32) -> u32 {
        let mut clock = Clock::default();
        let image_duration = Duration::from_secs(1) / images_per_second;
        (0..10 * images_per_second)
            .map(|_| clock.advance(image_duration))
            .sum()
    }

    #[test]
    fn short_time_gives_no_update() {
        assert_eq!(Clock::default().advance(Duration::ZERO), 0);
        assert_eq!(Clock::default().advance(Duration::from_millis(16)), 0);
    }

    #[test]
    fn each_step_gives_one_update() {
        let mut clock = Clock::default();
        assert_eq!(clock.advance(UPDATE_DURATION), 1);
        assert_eq!(clock.advance(UPDATE_DURATION * 3), 3);
    }

    #[test]
    fn remaining_time_is_kept_for_later() {
        let mut clock = Clock::default();
        assert_eq!(clock.advance(Duration::from_millis(10)), 0);
        assert_eq!(clock.advance(Duration::from_millis(10)), 1);
        // 3.3 ms were left: 13.4 ms more are enough.
        assert_eq!(clock.advance(Duration::from_micros(13_400)), 1);
    }

    #[test]
    fn display_rate_does_not_change_the_game_speed() {
        for images_per_second in [10, 30, 60, 75, 144, 1000] {
            let updates = updates_in_ten_seconds(images_per_second);
            // The last update may still be pending, as image durations are rounded.
            assert!(
                (599..=600).contains(&updates),
                "{updates} updates at {images_per_second} images per second"
            );
        }
    }

    #[test]
    fn delay_after_a_long_freeze_is_dropped() {
        let mut clock = Clock::default();
        assert_eq!(clock.advance(Duration::from_secs(10)), 6);
        assert_eq!(clock.advance(Duration::from_millis(1)), 0);
    }

    #[test]
    fn interpolation_follows_the_pending_time() {
        let mut clock = Clock::default();
        assert_eq!(clock.interpolation(), 0.0);

        clock.advance(UPDATE_DURATION / 2);
        assert!((clock.interpolation() - 0.5).abs() < 1e-3);

        // The update happens: back to where the previous one was.
        clock.advance(UPDATE_DURATION / 2);
        assert!(clock.interpolation() < 1e-3);
    }

    #[test]
    fn interpolation_stays_between_0_and_1() {
        let mut clock = Clock::default();
        for milliseconds in [0, 3, 16, 17, 40, 99, 100, 101, 5_000, 1] {
            clock.advance(Duration::from_millis(milliseconds));
            assert!((0.0..=1.0).contains(&clock.interpolation()));
        }
    }
}
