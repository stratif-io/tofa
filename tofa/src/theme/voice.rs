/// Brand voice string templates. Use with format!().
/// Example: voice::COPIED.replace("{account}", "github")
pub const ADDED_OK: &str = "Sir Wink's got it. 😉";
pub const COPIED: &str = "Copied · {account}";
pub const NO_MATCH: &str = "no accounts match \"{query}\"";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copied_formats_correctly() {
        let msg = COPIED.replace("{account}", "github");
        assert_eq!(msg, "Copied · github");
    }
}
