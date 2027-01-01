//! Gives the program its icon.

use std::{env, io};

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .set("ProductName", "Snake")
            .set("FileDescription", "Snake")
            .compile()?;
    }
    Ok(())
}
