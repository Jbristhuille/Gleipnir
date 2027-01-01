//! Records the time spent on each image, to study it once the game is closed.

use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
    time::Duration,
};

/// Time spent on an image.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ImageTimes {
    /// When it was drawn, since the game started.
    at: Duration,
    /// Updates and preparation of the image, without waiting for the screen.
    cpu: Duration,
    /// Unknown if the graphics card did not measure it, or has not answered yet.
    gpu: Option<Duration>,
}

/// The times of all images. They stay in memory, as writing them during the game would slow it
/// down.
pub struct Profile {
    path: PathBuf,
    file: File,
    images: Vec<ImageTimes>,
}

impl Profile {
    /// Creates the file right away, to report a wrong path before the game starts. An existing
    /// file is replaced.
    pub fn create(path: &Path) -> io::Result<Self> {
        Ok(Self {
            path: path.into(),
            file: File::create(path)?,
            images: Vec::new(),
        })
    }

    pub fn add_image(&mut self, at: Duration, cpu: Duration) {
        self.images.push(ImageTimes { at, cpu, gpu: None });
    }

    /// Completes an image, given its number from 0. The graphics card answers a little later.
    pub fn set_gpu_time(&mut self, image: usize, gpu: Duration) {
        if let Some(times) = self.images.get_mut(image) {
            times.gpu = Some(gpu);
        }
    }

    /// Writes the file, and returns a summary for the player.
    pub fn finish(self) -> io::Result<String> {
        let mut output = BufWriter::new(self.file);
        write_csv(&self.images, &mut output)?;
        output.flush()?;
        Ok(format!(
            "{}\nMesures enregistrées dans {}",
            summarize(&self.images),
            self.path.display()
        ))
    }
}

fn write_csv(images: &[ImageTimes], output: &mut impl Write) -> io::Result<()> {
    writeln!(output, "time_s,cpu_ms,gpu_ms")?;
    for image in images {
        let gpu = image
            .gpu
            .map_or(String::new(), |gpu| format!("{:.4}", milliseconds(gpu)));
        writeln!(
            output,
            "{:.4},{:.4},{gpu}",
            image.at.as_secs_f64(),
            milliseconds(image.cpu)
        )?;
    }
    Ok(())
}

fn summarize(images: &[ImageTimes]) -> String {
    let cpu = images.iter().map(|image| image.cpu).collect();
    let gpu = images.iter().filter_map(|image| image.gpu).collect();
    format!(
        "{} images\nCPU : {}\nGPU : {}",
        images.len(),
        describe(cpu),
        describe(gpu)
    )
}

/// Describes times by their median and extremes: an average would hide the stutters.
fn describe(mut times: Vec<Duration>) -> String {
    times.sort_unstable();
    let Some(slowest) = times.last() else {
        return "non mesuré".into();
    };
    format!(
        "médiane {:.3} ms, 99 % sous {:.3} ms, max {:.3} ms",
        milliseconds(percentile(&times, 50)),
        milliseconds(percentile(&times, 99)),
        milliseconds(*slowest)
    )
}

/// Returns the time that a percentage of the sorted times do not exceed.
fn percentile(sorted: &[Duration], percentage: usize) -> Duration {
    let rank = (sorted.len() * percentage).div_ceil(100);
    sorted[rank.max(1) - 1]
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(at: u64, cpu: u64, gpu: Option<u64>) -> ImageTimes {
        ImageTimes {
            at: Duration::from_millis(at),
            cpu: Duration::from_micros(cpu),
            gpu: gpu.map(Duration::from_micros),
        }
    }

    #[test]
    fn file_has_one_line_per_image() {
        let images = [image(0, 500, Some(125)), image(16, 1250, None)];
        let mut output = Vec::new();
        write_csv(&images, &mut output).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "time_s,cpu_ms,gpu_ms\n0.0000,0.5000,0.1250\n0.0160,1.2500,\n"
        );
    }

    #[test]
    fn percentiles_ignore_rare_slow_images() {
        let mut times = vec![Duration::from_millis(1); 99];
        times.push(Duration::from_millis(50));
        assert_eq!(percentile(&times, 50), Duration::from_millis(1));
        assert_eq!(percentile(&times, 99), Duration::from_millis(1));
        assert_eq!(percentile(&times, 100), Duration::from_millis(50));
        assert_eq!(percentile(&times[99..], 50), Duration::from_millis(50));
    }

    #[test]
    fn summary_gives_median_and_slowest_image() {
        let images = [
            image(0, 9000, None),
            image(1, 1000, None),
            image(2, 2000, None),
        ];
        assert_eq!(
            summarize(&images),
            "3 images\n\
             CPU : médiane 2.000 ms, 99 % sous 9.000 ms, max 9.000 ms\n\
             GPU : non mesuré"
        );
    }

    #[test]
    fn summary_of_no_image_does_not_fail() {
        assert!(summarize(&[]).starts_with("0 images"));
    }
}
