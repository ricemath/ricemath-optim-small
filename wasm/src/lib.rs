//! Numbered WebAssembly calls over the core API.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_calls_clear_results() {
        let mut out = vec![9.0];
        assert!(call::<f64>(u32::MAX, &[], &mut out).is_err());
        assert!(out.is_empty());
        STATE.with(|s| s.borrow_mut().args = vec![]);
        assert_eq!(run::<f64>(0), 100);
        STATE.with(|s| assert!(s.borrow().out.is_empty()));
    }
}
