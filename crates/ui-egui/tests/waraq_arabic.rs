//! TextureWaraq: renders the Arabic interface offscreen so the images can be looked at (CI uploads them).
//!
//! WARAQ_SHOTS=<dir> cargo test -p texturecraft-ui-egui --test waraq_arabic -- --ignored

use std::path::{Path, PathBuf};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use texturecraft_engine::Session;
use texturecraft_engine::geom::primitives;
use texturecraft_ui_egui::TextureCraftApp;
use texturecraft_ui_egui::i18n::{self, tr};

fn out() -> PathBuf {
    let dir = std::env::var_os("WARAQ_SHOTS").map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("waraq-shots"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn save<S>(harness: &mut Harness<'_, S>, dir: &Path, name: &str) {
    harness.run_steps(8);
    harness.render().unwrap_or_else(|e| panic!("{name}: {e}")).save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
fn the_arabic_catalog_is_embedded_and_carries_the_new_name() {
    assert!(i18n::available("ar"), "build with CRAFT_I18N_DIR=<repo>/waraq-i18n");
    i18n::set_language("ar");
    for key in ["File", "About TextureWaraq", "More Waraq Apps", "More Waraq apps", "Off: turn on Let AI agents use this window."] {
        assert_ne!(tr(key), key, "no Arabic for {key:?}");
    }
    i18n::set_language("en");
}

/// Shaping and direction: joined letters, lam-alef, diacritics, mixed Arabic, Latin and digits.
#[test]
#[ignore]
fn arabic_specimen() {
    let mut fonts = texturecraft_ui_egui::fonts::UiFonts::default();
    let lines = [
        "الطبقات والأقنعة والمواد الذكية",
        "لا لأ لإ لآ — الإعدادات، الأدوات، الإضاءة",
        "مُحَمَّدٌ قَرَأَ الكِتَابَ ــ ّ ً ٌ ٍ",
        "الدقة 2048×2048 بكسل، الطبقة 3 من 12",
        "تصدير الملف model_v2.fbx إلى TextureWaraq (UV)",
        "٠١٢٣٤٥٦٧٨٩ ؟ ؛ ، «اقتباس»",
        "Layers and masks 0123456789",
    ];
    let mut harness = Harness::builder().with_size(egui::vec2(760.0, 420.0)).build_ui(move |ui| {
        fonts.update(ui.ctx(), "ar", false);
        for line in lines {
            ui.label(egui::RichText::new(line).size(26.0));
        }
    });
    save(&mut harness, &out(), "specimen");
}

#[test]
#[ignore]
fn arabic_app_screens() {
    let dir = out();
    let session = Session::new_project("مشروع تجريبي", primitives::material_ball(), "builtin:material_ball", None, 128).unwrap();
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1600.0, 960.0))
        .with_context_setup(texturecraft_ui_egui::framework::install_headless)
        .build_eframe(|cc| TextureCraftApp::new(cc, session));
    harness.state_mut().ui.prefs.language = "ar".into();
    save(&mut harness, &dir, "main");
    for (top, name) in [("File", "menu-file"), ("Edit", "menu-edit"), ("Help", "menu-help")] {
        harness.run_steps(3);
        harness.get_by_label(tr(top)).click();
        save(&mut harness, &dir, name);
        harness.key_press(egui::Key::Escape);
        harness.run_steps(4);
    }
    harness.state_mut().ui.windows.about = true;
    save(&mut harness, &dir, "about");
    harness.state_mut().ui.windows.about = false;
    harness.state_mut().ui.windows.settings = true;
    save(&mut harness, &dir, "settings");
}
