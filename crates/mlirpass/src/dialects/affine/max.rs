
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(affine_ops::Max)]
    fn single_result_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Max<'a>) -> bool { single_result_min_max(rw, op) }

    #[rewrite(affine_ops::Max)]
    fn deduplicate_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Max<'a>) -> bool { dedup_min_max(rw, op, MinMax::Max) }

    #[rewrite(affine_ops::Max)]
    fn merge_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Max<'a>) -> bool { merge_min_max(rw, op, MinMax::Max) }

    #[rewrite(affine_ops::Max)]
    fn simplify_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine_ops::Max<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 0) else { return false };
        rw.replace_by(op, affine_ops::Max { map, map_operands: ops, ..o });
        true
    }

    #[rewrite(affine_ops::Max)]
    fn order_affine_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Max<'a>) -> bool { order_min_max(rw, op, MinMax::Max) }
