
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(spirv::SelectOp, benefit = 4)]
    fn convert_comparison_into_clamp<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::SelectOp<'a>) -> bool {
        clamp(rw, op)
    }
