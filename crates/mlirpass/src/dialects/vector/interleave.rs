
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::InterleaveOp)]
    fn interleave_deinterleave_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InterleaveOp<'a>) -> bool {
        let b = &*rw.body;
        let (l, r) = (b[op].operands()[0], b[op].operands()[1]);
        let (Def::Result(dl, 0), Def::Result(dr, 1)) = (b[l].def, b[r].def) else { return false };
        if dl != dr || !b[dl].is::<vector::DeinterleaveOp>() {
            return false;
        }
        let src = b[dl].operands()[0];
        rw.replace_op(op, &[src]);
        true
    }
