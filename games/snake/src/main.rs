use std::error::Error;

use engine::WindowConfig;

fn main() -> Result<(), Box<dyn Error>> {
    engine::run(WindowConfig {
        title: "Snake".into(),
        width: 1280,
        height: 720,
    })
}
