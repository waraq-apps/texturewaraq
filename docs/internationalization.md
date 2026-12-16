# Interface translations

TextureWaraq uses the `waraq-i18n` runtime from waraq-libs and optional catalogs from
[waraq-i18n](https://github.com/waraq-apps/waraq-i18n).

Set `WARAQ_I18N_DIR` to the absolute path of a waraq-i18n checkout before building.
The build embeds `locales/<locale>/common.tsv` and `texturewaraq.tsv`. Without catalog input,
the application uses English. `WARAQ_I18N_REQUIRED=1` makes missing/invalid input a build error.
The same catalogs are embedded for native and WebAssembly builds; no runtime files are needed.

Feature changes add English strings through `tr`, `n_` or `trf`. Translations belong in
waraq-i18n PRs. A missing translation displays English and does not block a feature or release.
Run `cargo test -p texturewaraq-ui-egui translation_coverage_report -- --nocapture` with
catalog input to inspect untranslated and unused/shared keys. Shared catalogs contain other
apps' strings, so unused shared keys are informational, not candidates for automatic deletion.

The initial migration is tracked in storytold/texturewaraq#419. Catalog changes must merge
before the application cutover, and translations landing meanwhile need a final sync.
Saved `pt-BR` and `zh-Hans` preferences retain their original spelling and meaning.

## CI and release catalog revision

`waraq-i18n.rev` pins the catalog commit. The shared waraq-common-actions gate and release
workflows read this file, check out waraq-apps/waraq-i18n and set WARAQ_I18N_DIR together with
WARAQ_I18N_REQUIRED=1. No application workflow changes are needed.

The catalog commit must be available in waraq-apps/waraq-i18n before merging the app cutover.
After a squash or rebase merge of the companion catalog PR, update the pin to the resulting
upstream commit and rerun validation before merging TextureWaraq.
