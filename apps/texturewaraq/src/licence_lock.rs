//! The licence lock of TextureWaraq (the rule of every Waraq program): the signed licence from
//! waraqapps.com decides whether the program starts. A locked program shows only the licence screen
//! (`LockPolicy::Refuse`); the owner's computer is never locked.

use waraq_licence::ui::{AppName, Gate};
use waraq_licence::{Config, LockPolicy};

/// The licence settings of the program: its product id on the site, and the policy that refuses to start.
pub fn config() -> Config {
    Config::new(texturewaraq_core::LICENCE_PRODUCT, env!("CARGO_PKG_VERSION")).policy(LockPolicy::Refuse)
}

/// The gate the window calls every frame. Until an Arabic name is approved the English name is passed twice.
pub fn gate() -> Gate {
    Gate::start(config(), AppName::new("TextureWaraq", "TextureWaraq"))
}

/// The interface language the licence screens use.
pub fn lang_of(code: &str) -> waraq_licence::ui::Lang {
    waraq_licence::ui::Lang::from_tag(code)
}

/// The first start shows the interface in Arabic (Aaref's rule, 16 Dec 2026): a marker file beside the saved
/// settings remembers that this has happened, so a later switch to another language is kept.
pub fn arabic_on_first_run(folder: Option<&std::path::Path>, language: &mut String) {
    let Some(folder) = folder else { return };
    let marker = folder.join("first-run-language.done");
    if marker.exists() {
        return;
    }
    if language.is_empty() {
        *language = "ar".into();
    }
    let _ = std::fs::create_dir_all(folder);
    let _ = std::fs::write(marker, "ar\n");
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use base64::{Engine, engine::general_purpose::STANDARD};
    use p256::ecdsa::{Signature, SigningKey, signature::Signer};
    use serde_json::{Value, json};
    use waraq_licence::{Licence, LockPolicy, Mode, net::NoNetwork, token::b64url};

    use super::*;

    const DAY: i64 = 86_400;
    // 2026-12-16 12:00 UTC
    const NOW: i64 = 1_797_163_200 + 3 * DAY;

    fn key() -> SigningKey {
        SigningKey::from_slice(&[7u8; 32]).expect("a fixed test key")
    }

    fn licence(dir: &std::path::Path, now: i64) -> Licence {
        let mut cfg = config();
        cfg.data_dir = dir.to_path_buf();
        cfg.bypass = false;
        cfg.public_key = STANDARD.encode(&key().verifying_key().to_encoded_point(false).as_bytes()[1..]);
        cfg.clock = Arc::new(move || now);
        Licence::with_transport(cfg, Arc::new(NoNetwork))
    }

    fn token(device: &str, plan: &str, end: Value, owner: bool) -> String {
        let payload = json!({
            "v": 1, "sub": "user@example.com", "name": "User", "deviceId": device,
            "products": { texturewaraq_core::LICENCE_PRODUCT: { "plan": plan, "start": "2026-01-01", "end": end } },
            "iat": NOW, "checkBy": if owner { Value::Null } else { json!(NOW + 30 * DAY) },
        });
        let body = b64url(payload.to_string().as_bytes());
        let sig: Signature = key().sign(body.as_bytes());
        format!("{body}.{}", b64url(&sig.to_bytes()))
    }

    fn temp() -> std::path::PathBuf {
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("texturewaraq-licence-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temp folder");
        dir
    }

    #[test]
    fn the_program_asks_the_site_for_the_texture_product_and_refuses_when_locked() {
        let cfg = config();
        assert_eq!(cfg.product, "texture");
        assert_eq!(cfg.policy, LockPolicy::Refuse);
    }

    #[test]
    fn without_a_licence_the_program_is_locked() {
        let l = licence(&temp(), NOW);
        let status = l.evaluate();
        assert_eq!(status.mode, Mode::Activate);
        assert!(!status.can_edit());
    }

    #[test]
    fn an_ended_plan_locks_after_the_grace_days() {
        let dir = temp();
        let l = licence(&dir, NOW);
        let ended = token(l.device_id(), "1y", json!("2026-10-01"), false);
        assert!(l.accept(&ended));
        assert!(l.evaluate().is_locked());
    }

    #[test]
    fn the_owner_is_never_locked() {
        let dir = temp();
        let l = licence(&dir, NOW);
        assert!(l.accept(&token(l.device_id(), "owner", Value::Null, true)));
        for years in [0, 1, 10] {
            let later = licence(&dir, NOW + years * 366 * DAY);
            let status = later.evaluate();
            assert_eq!(status.mode, Mode::Full, "{years} years later");
            assert!(status.owner);
        }
    }

    #[test]
    fn the_first_run_is_arabic_and_a_later_choice_is_kept() {
        let dir = temp();
        let mut language = String::new();
        arabic_on_first_run(Some(&dir), &mut language);
        assert_eq!(language, "ar");
        assert!(dir.join("first-run-language.done").exists());
        // The user switches to English; the next start keeps it, and "system" is not turned into Arabic again.
        let mut chosen = "en".to_string();
        arabic_on_first_run(Some(&dir), &mut chosen);
        assert_eq!(chosen, "en");
        let mut system = String::new();
        arabic_on_first_run(Some(&dir), &mut system);
        assert_eq!(system, "");
    }

    #[test]
    fn an_existing_choice_is_not_replaced_on_the_first_run() {
        let dir = temp();
        let mut language = "de".to_string();
        arabic_on_first_run(Some(&dir), &mut language);
        assert_eq!(language, "de");
    }
}
