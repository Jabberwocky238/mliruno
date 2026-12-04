
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::TileOp)]
    fn remove_broadcast_tile_from_binary_elementwise<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::TileOp<'a>) -> bool {
        let b = &*rw.body;
        let out = b[op].results[0];
        if b[out].uses.len() != 1 {
            return false;
        }
        let Some(user) = b[out].uses.iter().next().map(|u| u.op) else { return false };
        let binary = b[user].operands().len() == 2 && b.has(user, mlirformat::Trait::TosaElementwiseOperator);
        if !binary && !b[user].is::<tosa::MulOp>() {
            return false;
        }
        let input = b[op].operands()[0];
        let (Some(id), Some(od)) = (dims_of(b, input), dims_of(b, out)) else { return false };
        let Some(multiples) = Tf::ints_of(b, b[op].operands()[1]) else { return false };
        let broadcast = multiples.iter().enumerate().all(|(i, m)| *m == 1 || (od.get(i).copied().flatten().is_some() && id.get(i) == Some(&Some(1))));
        if !broadcast {
            return false;
        }
        let (l, r) = (b[user].operands()[0], b[user].operands()[1]);
        let other = if l == out { r } else { l };
        let (Some(other_dims), Some(tile_dims), Some(user_dims)) = (Tf::dims64(&b[other].ty), Tf::dims64(&b[input].ty), Tf::dims64(&b[b[user].results[0]].ty)) else { return false };
        if Broadcast::shape(&other_dims, &tile_dims).is_none_or(|s| s != user_dims) {
            return false;
        }
        rw.set_before(user);
        let mut map = crate::Mapping::default();
        map.map(out, input);
        let new = rw.clone(user, &mut map);
        let results = rw.body[new].results.to_vec();
        rw.replace_op(user, &results);
        true
    }
