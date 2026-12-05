
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(linalg_hand::Transpose)]
    fn fold_transpose_splat_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Transpose<'a>) -> bool {
        rw.splat_through(op, false)
    }

    #[rewrite(linalg_hand::Transpose)]
    fn fold_fill_with_transpose<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Transpose<'a>) -> bool {
        let b = &*rw.body;
        let Some(f) = b.def_of::<linalg_hand::Fill>(b[op].operands()[0]) else { return false };
        let (value, init) = (b[f].operands()[0], b[op].operands()[1]);
        rw.set_before(op);
        let r = rw.fill(value, init);
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(linalg_hand::Transpose)]
    fn fold_transpose_with_transpose<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Transpose<'a>) -> bool {
        let b = &*rw.body;
        let Some(d) = b.def_of::<linalg_hand::Transpose>(b[op].operands()[0]) else { return false };
        let folded = Lg::permute(&b.dense_i64(d, "permutation"), &b.dense_i64(op, "permutation"));
        let (input, init) = (b[d].operands()[0], b[op].operands()[1]);
        rw.set_before(op);
        let r = rw.transpose(input, init, &folded);
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(linalg_hand::Transpose)]
    fn swap_transpose_with_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Transpose<'a>) -> bool {
        let b = &*rw.body;
        let input = b[op].operands()[0];
        let Some(bc) = b.def_of::<linalg_hand::Broadcast>(input).filter(|_| b.uses_len(input) == 1) else { return false };
        let (dims, perm) = (b.dense_i64(bc, "dimensions"), b.dense_i64(op, "permutation"));
        let result_perm = Lg::drop_dims(&perm, &dims);
        let inv = Lg::invert(&perm);
        let result_dims: Vec<i64> = dims.iter().map(|d| inv[*d as usize]).collect();
        let (src, init) = (b[bc].operands()[0], b[op].operands()[1]);
        let (shape, elem) = (Lg::dims(&b[src].ty).unwrap_or_default(), b[src].ty.element_type().clone());
        rw.set_before(op);
        let mut sizes = Vec::new();
        for (i, d) in shape.iter().enumerate() {
            sizes.push(if *d == Dim::DYNAMIC { Ofr::V(rw.tensor_dim(src, i)) } else { Ofr::C(*d) });
        }
        let empty = rw.empty(&Lg::permute(&sizes, &result_perm), elem);
        let t = rw.transpose(src, empty, &result_perm)[0];
        let r = rw.broadcast(t, init, &result_dims);
        rw.replace_op(op, &r);
        true
    }
