
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_create_mask<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let perm = b.dense_array(op, "permutation");
        let rt = b.result_ty(op);
        if let Some(cm) = b.def_of::<vector::CreateMaskOp>(src) {
            let ops: Vec<ValueId> = perm.iter().map(|p| b[cm].operands()[*p as usize]).collect();
            { let o_: &[ValueId] = &ops; rw.replace_by(op, vector::CreateMaskOp { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt, ..Default::default() }) };
            return true;
        }
        let Some(cm) = b.def_of::<vector::ConstantMaskOp>(src) else { return false };
        let dims = b.dense_array(cm, "mask_dim_sizes");
        let new: Vec<i64> = perm.iter().map(|p| dims[*p as usize]).collect();
        rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&new), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(sc) = b.def_of::<vector::ShapeCastOp>(b[op].operands()[0]) else { return false };
        if !b.order_preserving(op) {
            return false;
        }
        let (s, rt) = (b[sc].operands()[0], b.result_ty(op));
        rw.replace_shape_cast(op, s, rt)
    }

    #[rewrite(vector::TransposeOp)]
    fn transpose_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(parent) = b.def_of::<vector::TransposeOp>(b[op].operands()[0]) else { return false };
        let (p1, p2) = (b.dense_array(parent, "permutation"), b.dense_array(op, "permutation"));
        let perm: Vec<i64> = p2.iter().map(|i| p1[*i as usize]).collect();
        let (s, rt) = (b[parent].operands()[0], b.result_ty(op));
        rw.replace_by(op, vector::TransposeOp { vector: s, permutation: Attribute::dense_i64(&perm), vector_ty: rw.body[s].ty.clone(), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = splat_source(b, b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        rw.replace_broadcast(op, s, rt)
    }

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_from_elements<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(fe) = b.def_of::<vector::FromElementsOp>(b[op].operands()[0]) else { return false };
        let (Some((ss, _)), rt) = (vshape(&b.result_ty(fe)), b.result_ty(op)) else { return false };
        let Some((ds, _)) = vshape(&rt) else { return false };
        let perm = b.dense_array(op, "permutation");
        let mut inv = vec![0usize; perm.len()];
        for (i, p) in perm.iter().enumerate() {
            inv[*p as usize] = i;
        }
        let (sst, dst) = (strides(&ss), strides(&ds));
        let old = b[fe].operands();
        let n: i64 = ds.iter().product();
        let new: Vec<ValueId> = (0..n)
            .map(|lin| {
                let mut rest = lin;
                let di: Vec<i64> = dst.iter().map(|s| { let q = rest / s; rest %= s; q }).collect();
                let si: Vec<i64> = (0..ss.len()).map(|j| di[inv[j]]).collect();
                old[linearize(&si, &sst) as usize]
            })
            .collect();
        { let o_: &[ValueId] = &new; rw.replace_by(op, vector::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: rw.body.types(&o_[0..]), dest: rt, ..Default::default() }) };
        true
    }

    #[rewrite(vector::TransposeOp)]
    fn fold_transpose_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(bc) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let src = b[bc].operands()[0];
        let rt = b.result_ty(op);
        if let Some((is, _)) = vshape(&b[src].ty) {
            let perm = b.dense_array(op, "permutation");
            let delta = vrank(&rt).unwrap_or(0) - is.len();
            let mut low = 0usize;
            for i in 0..is.len() {
                let end = is[i] != 1 || (i != 0 && is[i - 1] != 1);
                if end {
                    let high = i + delta;
                    if (low..high).any(|k| (perm[k] as usize) < low || perm[k] as usize >= high) {
                        return false;
                    }
                    low = high;
                }
            }
        }
        rw.replace_broadcast(op, src, rt)
    }
