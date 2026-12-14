//! Placeholder integration test so CI exercises the test harness from day one.
//! Replace with real executor tests in milestone 1.

#[test]
fn crate_links() {
    // Referencing a module path ensures the crate builds and links.
    let _ = core::any::type_name::<fn()>();
}
