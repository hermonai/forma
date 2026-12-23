// The root of each engine test binary includes this file (`include!`), so its tests name these as
// `crate::session()` and so on. Every session a test makes comes from here: the commands of the
// family crates (crates/engine-*) are installed first (`forma_engine_app::install`), and a
// command lookup before that panics.

/// [`forma_engine::Session::default`], with every command family installed.
#[allow(dead_code)]
pub(crate) fn session() -> forma_engine::Session {
    forma_engine_app::install();
    forma_engine::Session::default()
}

/// [`forma_engine::Session::new`], with every command family installed.
#[allow(dead_code)]
pub(crate) fn session_new(doc: forma_doc::Document) -> forma_engine::Session {
    forma_engine_app::install();
    forma_engine::Session::new(doc)
}

/// [`forma_engine::Session::opened_at`], with every command family installed.
#[allow(dead_code)]
pub(crate) fn session_opened_at(
    doc: forma_doc::Document,
    saved: Option<&forma_doc::SavedModel>,
    path: Option<&str>,
) -> forma_engine::Session {
    forma_engine_app::install();
    forma_engine::Session::opened_at(doc, saved, path)
}
