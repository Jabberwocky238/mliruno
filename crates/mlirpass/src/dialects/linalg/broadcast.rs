
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(linalg_hand::Broadcast)]
    fn erase_identity_broadcast_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Broadcast<'a>) -> bool {
        rw.erase_identity(op)
    }

    #[rewrite(linalg_hand::Broadcast)]
    fn fold_broadcasts<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Broadcast<'a>) -> bool {
        let b = &*rw.body;
        let (input, init) = (b[op].operands()[0], b[op].operands()[1]);
        let Some(d) = b.def_of::<linalg_hand::Broadcast>(input) else { return false };
        let dims = b.dense_i64(op, "dimensions");
        let rank = Lg::dims(&b[init].ty).map_or(0, |d| d.len()) as i64;
        let map: Vec<i64> = (0..rank).filter(|x| !dims.contains(x)).collect();
        let mut folded = dims.clone();
        folded.extend(b.dense_i64(d, "dimensions").into_iter().map(|x| map[x as usize]));
        folded.sort_unstable();
        let src = b[d].operands()[0];
        rw.set_before(op);
        let r = rw.broadcast(src, init, &folded);
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(linalg_hand::Broadcast)]
    fn fold_broadcast_splat_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Broadcast<'a>) -> bool {
        rw.splat_through(op, true)
    }
