//! Where ADD Design lives on the web: one table, so the Help menu, the About window, the start
//! screen, the CLI and the MCP server agree.
//!
//! ADD Design is ADD Individual Solutions Ltd's modified version of DesignCraft. Its links point
//! only at this fork's public GitHub repository and issue tracker; the ArtCraft community and
//! website links of the original are not part of ADD Design.

use serde_json::{Value, json};

/// The app's short name, used in the repository URLs (`github.com/DanielPierre2023/{APP}`).
pub const APP: &str = "add-design";
/// ADD Design's source repository.
pub const GITHUB: &str = "https://github.com/DanielPierre2023/add-design";
/// Where to report bugs and request features.
pub const ISSUES: &str = "https://github.com/DanielPierre2023/add-design/issues";
/// The app's web page: its repository (the MCP server's `websiteUrl`, the `appPage` link).
pub const APP_PAGE: &str = GITHUB;

/// All links as JSON (the `app.links` command).
pub fn all() -> Value {
    json!({
        "appPage": APP_PAGE,
        "github": GITHUB,
        "issues": ISSUES,
    })
}

/// A link by key (`appPage`, `github`, `issues`).
pub fn get(key: &str) -> Option<&'static str> {
    Some(match key {
        "appPage" => APP_PAGE,
        "github" => GITHUB,
        "issues" => ISSUES,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_follow_the_app_slug() {
        assert!(GITHUB.ends_with(&format!("/DanielPierre2023/{APP}")));
        assert!(ISSUES.starts_with(GITHUB));
        for k in ["appPage", "github", "issues"] {
            assert!(get(k).is_some_and(|u| u.starts_with("https://")), "{k}");
            assert_eq!(all()[k], get(k).unwrap());
        }
    }

    #[test]
    fn the_original_community_links_are_not_offered() {
        for k in ["discord", "website"] {
            assert!(get(k).is_none(), "{k}");
            assert!(all().get(k).is_none(), "{k}");
        }
    }
}
