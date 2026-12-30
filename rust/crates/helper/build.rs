// SPDX-License-Identifier: GPL-3.0-or-later
//! Embeds the requireAdministrator manifest in the helper binary.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    embed_resource::compile_for("helper.rc", ["fpm-helper"], embed_resource::NONE)
        .manifest_required()
        .expect("embed helper manifest");
}
