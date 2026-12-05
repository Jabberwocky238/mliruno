
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(affine::AffinePrefetchOp)]
    fn simplify_affine_prefetch<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine::AffinePrefetchOp<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 1) else { return false };
        rw.replace_by(op, affine::AffinePrefetchOp { map, indices: ops, ..o });
        true
    }
