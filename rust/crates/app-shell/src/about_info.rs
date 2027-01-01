// SPDX-License-Identifier: GPL-3.0-or-later
//! About-card data for the Settings page.

use serde_json::{Value, json};

fn build_date() -> String {
    let Ok(exe) = std::env::current_exe() else {
        return "Unavailable".to_owned();
    };
    let Ok(modified) = exe.metadata().and_then(|meta| meta.modified()) else {
        return "Unavailable".to_owned();
    };
    fpm_win::local_timestamp(modified).map_or_else(
        |_| "Unavailable".to_owned(),
        |text| text.chars().take(16).collect(),
    )
}

pub(crate) fn about_json() -> Value {
    json!({
        "version": format!("Version {}", env!("CARGO_PKG_VERSION")),
        "versionNumber": env!("CARGO_PKG_VERSION"),
        "commit": "Commit not available in this build",
        "commitFull": "Unavailable",
        "buildDate": build_date(),
        "channel": if cfg!(debug_assertions) { "Debug" } else { "Release" },
        "licence": "GPL-3.0-or-later",
        "repository": "github.com/farmanullah1/FPM",
        "email": "farmanullahansari999@gmail.com",
        "links": {
            "repository": "https://github.com/farmanullah1/FPM",
            "licence": "https://github.com/farmanullah1/FPM/blob/main/LICENSE",
            "notices": "https://github.com/farmanullah1/FPM/blob/main/THIRD_PARTY_NOTICES.md",
            "releases": "https://github.com/farmanullah1/FPM/releases",
            "issues": "https://github.com/farmanullah1/FPM/issues"
        }
    })
}
