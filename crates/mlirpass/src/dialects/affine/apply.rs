
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(affine_ops::Apply)]
    fn simplify_affine_apply<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine_ops::Apply<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 0) else { return false };
        rw.replace_by(op, affine_ops::Apply { map, map_operands: ops, ..o });
        true
    }
