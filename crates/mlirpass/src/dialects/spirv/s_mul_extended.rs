
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(spirv::SMulExtendedOp)]
    fn s_mul_extended_fold<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::SMulExtendedOp<'a>) -> bool {
        mul_extended(rw, op, true)
    }
