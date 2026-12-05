
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(affine_ops::Load)]
    fn simplify_affine_load<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine_ops::Load<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 1) else { return false };
        rw.replace_by(op, affine_ops::Load { map, indices: ops, ..o });
        true
    }
