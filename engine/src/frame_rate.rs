//! Measures how smoothly images are shown.

use std::time::Duration;

/// Short enough to follow changes, long enough to be read.
const PERIOD: Duration = Duration::from_millis(500);

/// What happened during a period.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameRate {
    pub images_per_second: f32,
    /// Longest time between two images. It reveals stutters, which the average hides.
    pub slowest_image: Duration,
}

#[derive(Default)]
pub struct FrameRateMeter {
    images: u32,
    elapsed: Duration,
    slowest_image: Duration,
}

impl FrameRateMeter {
    /// Counts an image, given the time since the previous one. Returns the result at the end of
    /// each period, then starts a new one.
    pub fn add_image(&mut self, duration: Duration) -> Option<FrameRate> {
        self.images += 1;
        self.elapsed += duration;
        self.slowest_image = self.slowest_image.max(duration);

        if self.elapsed < PERIOD {
            return None;
        }
        let finished = std::mem::take(self);
        Some(FrameRate {
            images_per_second: finished.images as f32 / finished.elapsed.as_secs_f32(),
            slowest_image: finished.slowest_image,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEN_MS: Duration = Duration::from_millis(10);

    /// Adds images of ten milliseconds until the end of the period.
    fn finish_period(meter: &mut FrameRateMeter) -> FrameRate {
        (0..50)
            .find_map(|_| meter.add_image(TEN_MS))
            .expect("the period should be over")
    }

    #[test]
    fn nothing_is_returned_before_the_end_of_the_period() {
        let mut meter = FrameRateMeter::default();
        for _ in 0..49 {
            assert_eq!(meter.add_image(TEN_MS), None);
        }
        assert!(meter.add_image(TEN_MS).is_some());
    }

    #[test]
    fn regular_images_give_their_rate() {
        let result = finish_period(&mut FrameRateMeter::default());
        assert!((result.images_per_second - 100.0).abs() < 0.01);
        assert_eq!(result.slowest_image, TEN_MS);
    }

    #[test]
    fn slowest_image_is_found_among_the_others() {
        let mut meter = FrameRateMeter::default();
        let stutter = Duration::from_millis(80);
        meter.add_image(TEN_MS);
        meter.add_image(stutter);

        let result = finish_period(&mut meter);
        assert_eq!(result.slowest_image, stutter);
        // 43 images in 500 ms.
        assert!((result.images_per_second - 86.0).abs() < 0.01);
    }

    #[test]
    fn each_period_starts_from_zero() {
        let mut meter = FrameRateMeter::default();
        // A single very long image is a period by itself.
        let slow = meter.add_image(Duration::from_secs(1)).unwrap();
        assert!((slow.images_per_second - 1.0).abs() < 0.01);

        let next = finish_period(&mut meter);
        assert!((next.images_per_second - 100.0).abs() < 0.01);
        assert_eq!(next.slowest_image, TEN_MS);
    }
}
