
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(affine_ops::Min)]
    fn single_result_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Min<'a>) -> bool { single_result_min_max(rw, op) }

    #[rewrite(affine_ops::Min)]
    fn deduplicate_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Min<'a>) -> bool { dedup_min_max(rw, op, MinMax::Min) }

    #[rewrite(affine_ops::Min)]
    fn merge_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Min<'a>) -> bool { merge_min_max(rw, op, MinMax::Min) }

    #[rewrite(affine_ops::Min)]
    fn simplify_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, o: affine_ops::Min<'a>) -> bool {
        let Some((map, ops)) = simplify_affine_op(rw.body, op, &o.map, 0) else { return false };
        rw.replace_by(op, affine_ops::Min { map, map_operands: ops, ..o });
        true
    }

    #[rewrite(affine_ops::Min)]
    fn order_affine_min<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::Min<'a>) -> bool { order_min_max(rw, op, MinMax::Min) }
