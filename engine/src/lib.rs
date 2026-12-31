//! The Gleipnir game engine.

/// Returns the engine name and version.
///
/// Placeholder proving that a game can call the engine, until it opens a window (T-012).
pub fn description() -> String {
    format!("Gleipnir engine {}", env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn description_contains_name_and_version() {
        assert_eq!(description(), "Gleipnir engine 0.1.0");
    }
}
