//! Project links (Help ▸ docs, the About dialog) and the Home screen's Waraq apps list.
//!
//! EffectWaraq is a modified version of EffectCraft by storytold (see WARAQ-NOTICE.md). The
//! ArtCraft community links were removed; the Home screen lists the other Waraq apps instead.

pub const APP_NAME: &str = "EffectWaraq";
/// The Waraq family's website: every entry of [`WARAQ_APPS`] opens it, and so does the Home
/// screen's waraqapps.com link.
pub const WARAQ_SITE: &str = "https://waraqapps.com";
/// This fork's repository: the Help menu's documentation pages are read from it.
pub const GITHUB: &str = "https://github.com/waraq-apps/effectwaraq";
pub const ISSUES: &str = "https://github.com/waraq-apps/effectwaraq/issues";

/// The other apps of the Waraq family, shown on the Home screen under "More Waraq apps":
/// (English name, Arabic name, URL). Edit names and links here; EffectWaraq itself is not listed.
pub const WARAQ_APPS: &[(&str, &str, &str)] = &[
    ("Waraq PDF", "وثائق ورق", WARAQ_SITE),
    ("Waraq Write", "مستندات ورق", WARAQ_SITE),
    ("Waraq Sheets", "جداول ورق", WARAQ_SITE),
    ("Waraq Slides", "عروض ورق", WARAQ_SITE),
    ("Waraq Mail", "بريد ورق", WARAQ_SITE),
    ("Waraq Meet", "اجتماعات ورق", WARAQ_SITE),
    ("PhotoWaraq", "صور ورق", WARAQ_SITE),
    ("LightWaraq", "ضوء ورق", WARAQ_SITE),
];

/// The "More Waraq apps" heading, in English and Arabic.
pub const WARAQ_APPS_TITLE: (&str, &str) = ("More Waraq apps", "برامج ورق الأخرى");

/// The link [`WARAQ_APPS`] gives for `name` (English or Arabic), else the Waraq website.
pub fn waraq_app_url(name: &str) -> &'static str {
    WARAQ_APPS.iter().find(|(en, ar, _)| en.eq_ignore_ascii_case(name) || *ar == name).map_or(WARAQ_SITE, |(_, _, url)| url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waraq_apps_open_their_links() {
        assert_eq!(WARAQ_APPS.len(), 8);
        assert!(WARAQ_APPS.iter().all(|(en, ar, url)| !en.is_empty() && !ar.is_empty() && url.starts_with("https://")));
        assert!(!WARAQ_APPS.iter().any(|(en, _, _)| *en == APP_NAME), "EffectWaraq is not listed");
        assert_eq!(waraq_app_url("Waraq PDF"), WARAQ_SITE);
        assert_eq!(waraq_app_url("unknown"), WARAQ_SITE);
    }
}
