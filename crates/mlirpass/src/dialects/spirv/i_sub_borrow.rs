
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(spirv::ISubBorrowOp)]
    fn i_sub_borrow_fold<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::ISubBorrowOp<'a>) -> bool {
        extended_binary(rw, op, true)
    }
