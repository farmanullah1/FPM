// SPDX-License-Identifier: GPL-3.0-or-later
//! The token that is the second factor after the user-only `ipc.json` (contract, "Transport").

/// 32 random bytes as 64 hex digits: long enough that guessing it over a named pipe is hopeless,
/// and short enough to stay one line in a log-free file.
///
/// # Errors
///
/// When the system's random source fails. A token that is not random would let another local
/// process drive the engine, so there is no fallback.
pub fn new_token() -> Result<String, String> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|error| format!("no random source for the token: {error}"))?;

    Ok(hex::encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_is_long_lowercase_hex() {
        let token = new_token().expect("a token");
        assert_eq!(token.len(), 64);
        assert!(
            token
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
    }

    #[test]
    fn two_tokens_are_never_the_same() {
        let first = new_token().expect("a token");
        let second = new_token().expect("another token");
        assert_ne!(first, second);
    }
}
