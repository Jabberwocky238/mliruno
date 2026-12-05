
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(spirv::IAddCarryOp)]
    fn i_add_carry_fold<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::IAddCarryOp<'a>) -> bool {
        extended_binary(rw, op, false)
    }
