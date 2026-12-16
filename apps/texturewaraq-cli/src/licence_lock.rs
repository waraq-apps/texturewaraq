//! The licence lock of the command-line tool: it needs the same licence as the app (product "texture").
//! Help and version output stay open. Signing in happens in the app (Help > Licence).

use waraq_licence::{Config, Licence, LockPolicy};

/// Exit code of a refused start.
pub const REFUSED: i32 = 3;

fn config() -> Config {
    Config::new(texturewaraq_core::LICENCE_PRODUCT, env!("CARGO_PKG_VERSION")).policy(LockPolicy::Refuse)
}

/// `--help`, `-h`, `--version` and `-V` print without a licence.
fn is_open(args: &[std::ffi::OsString]) -> bool {
    args.iter().any(|a| matches!(a.to_str(), Some("--help" | "-h" | "--version" | "-V")))
}

/// None when the program may run, else the message to print.
pub fn refusal(args: &[std::ffi::OsString]) -> Option<String> {
    if is_open(args) {
        return None;
    }
    let status = Licence::new(config()).evaluate();
    if status.can_edit() {
        return None;
    }
    Some("texturewaraq-cli: no valid TextureWaraq licence on this computer. Open TextureWaraq and sign in (Help > Licence), or manage your account at waraqapps.com.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_and_version_need_no_licence() {
        assert!(is_open(&["--version".into()]));
        assert!(is_open(&["info".into(), "--help".into()]));
        assert!(!is_open(&["info".into(), "a.twaraq".into()]));
    }

    #[test]
    fn the_command_line_uses_the_texture_product_and_refuses_when_locked() {
        let cfg = config();
        assert_eq!(cfg.product, "texture");
        assert_eq!(cfg.policy, LockPolicy::Refuse);
    }
}
