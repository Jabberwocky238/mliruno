
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::CopyOp)]
    fn fold_empty_copy<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::CopyOp<'a>) -> bool {
        let b = &*rw.body;
        let empty = |v: &ValueId| b[*v].ty.shape().is_some_and(|d| d.contains(&Dim::Static(0)));
        if !b[op].operands().iter().any(empty) {
            return false;
        }
        rw.erase_op(op);
        true
    }

    #[rewrite(memref::CopyOp)]
    fn fold_self_copy<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::CopyOp<'a>) -> bool {
        if rw.body[op].operands()[0] != rw.body[op].operands()[1] {
            return false;
        }
        rw.erase_op(op);
        true
    }
