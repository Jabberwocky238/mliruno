
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(linalg_hand::Generic)]
    fn erase_identity_generic_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Generic<'a>) -> bool {
        rw.erase_identity(op)
    }
