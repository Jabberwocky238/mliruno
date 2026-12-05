
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(affine::AffineVectorStoreOp)]
    fn simplify_affine_vector_store<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine::AffineVectorStoreOp<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 2) else { return false };
        rw.replace_by(op, affine::AffineVectorStoreOp { map, indices: ops, ..o });
        true
    }
