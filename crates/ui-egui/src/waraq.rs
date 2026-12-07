//! The Waraq family: what TextureWaraq shows in place of upstream's own links.

/// (English name, Arabic name) of the other Waraq apps; Arabic names only where the owner approved one.
const APPS: &[(&str, &str)] = &[
    ("Waraq PDF", "وثائق ورق"),
    ("Waraq Write", "مستندات ورق"),
    ("Waraq Sheets", "جداول ورق"),
    ("Waraq Slides", "عروض ورق"),
    ("Waraq Mail", "بريد ورق"),
    ("Waraq Meet", "اجتماعات ورق"),
    ("PhotoWaraq", "PhotoWaraq"),
    ("EffectWaraq", "EffectWaraq"),
    ("LightWaraq", "LightWaraq"),
    ("MaterialWaraq", "MaterialWaraq"),
];

/// The apps in the interface language, one wrapped line.
pub(crate) fn apps_line() -> String {
    let arabic = crate::i18n::current().code == "ar";
    APPS.iter().map(|(en, ar)| if arabic { *ar } else { *en }).collect::<Vec<_>>().join(if arabic { "، " } else { ", " })
}
