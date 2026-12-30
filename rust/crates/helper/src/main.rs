// SPDX-License-Identifier: GPL-3.0-or-later
//! Entry point for the one-shot elevated helper.

fn main() {
    #[cfg(windows)]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        std::process::exit(fpm_helper::server::run(&args));
    }
    #[cfg(not(windows))]
    {
        eprintln!("fpm-helper is a Windows-only executable.");
        std::process::exit(1);
    }
}
