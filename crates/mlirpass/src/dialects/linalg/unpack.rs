
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(linalg::UnPackOp)]
    fn fold_tensor_cast_un_pack_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::UnPackOp<'a>) -> bool {
        rw.relayout_cast(op)
    }

    #[rewrite(linalg::UnPackOp)]
    fn canonicalize_un_pack_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::UnPackOp<'a>) -> bool {
        rw.unpack_canonicalize(op)
    }
