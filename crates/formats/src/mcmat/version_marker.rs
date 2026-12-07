/// Only the version is needed before handing the full package to MaterialWaraq.
#[derive(serde::Deserialize)]
pub(super) struct VersionMarker {
    pub(super) version: u32,
}
