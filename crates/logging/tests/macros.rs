use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn debug_macro_evaluates_arguments_only_in_debug_builds() {
    static EVALUATED: AtomicUsize = AtomicUsize::new(0);
    logging::debug!("evaluated={}", {
        EVALUATED.fetch_add(1, Ordering::SeqCst);
        7
    });
    let expected = usize::from(cfg!(debug_assertions));
    assert_eq!(EVALUATED.load(Ordering::SeqCst), expected);
}
