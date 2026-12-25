//! Blockia heavy core. Owns the IR, the Command Bus, validation, codegen,
//! project IO and boot-test orchestration. The UI never mutates state itself.

pub const APP_NAME: &str = "Blockia";
pub const IR_VERSION: u32 = 1;

/// Locked export target pins (docs/00, docs/08).
pub const TARGET_MINECRAFT: &str = "26.4.1";
pub const TARGET_LOADER: &str = "0.20.1";
pub const TARGET_FABRIC_API: &str = "0.170.1+26.4.1";
pub const TARGET_LOOM: &str = "1.20";
pub const TARGET_GRADLE: &str = "9.9.4";
pub const TARGET_JAVA: u32 = 25;

pub fn target_summary() -> String {
    format!(
        "Fabric {TARGET_LOADER} / Minecraft {TARGET_MINECRAFT} / Fabric API {TARGET_FABRIC_API} / Loom {TARGET_LOOM} / Gradle {TARGET_GRADLE} / Java {TARGET_JAVA}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_match_locked_versions() {
        assert_eq!(TARGET_MINECRAFT, "26.4.1");
        assert_eq!(TARGET_LOADER, "0.20.1");
        assert_eq!(TARGET_FABRIC_API, "0.170.1+26.4.1");
        assert_eq!(TARGET_LOOM, "1.20");
        assert_eq!(TARGET_GRADLE, "9.9.4");
        assert_eq!(TARGET_JAVA, 25);
        assert!(target_summary().contains("26.4.1"));
    }
}
