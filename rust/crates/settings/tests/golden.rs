// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the C# oracle schema-version golden vectors (L36).

use std::path::PathBuf;

use fpm_golden::load_golden_file;
use fpm_settings::read_schema_version;

#[test]
fn schema_version_matches_all_golden_vectors() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../contracts/golden/fpm-settings/schema-version.json");
    let group = load_golden_file("fpm-settings", "schema-version", &path)
        .expect("fpm-settings/schema-version golden file must load cleanly");

    assert_eq!(group.vectors.len(), 9);

    for vector in &group.vectors {
        let json = vector
            .input
            .get("json")
            .and_then(serde_json::Value::as_str)
            .expect("input.json must be a string");
        let expected = i32::try_from(
            vector
                .expected
                .get("version")
                .and_then(serde_json::Value::as_i64)
                .expect("expected.version must be an integer"),
        )
        .expect("expected.version must fit in i32");

        let actual = read_schema_version(json);
        assert_eq!(actual, expected, "vector {} failed", vector.name);
    }
}
