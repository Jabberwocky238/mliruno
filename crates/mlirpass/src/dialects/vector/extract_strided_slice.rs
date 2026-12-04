
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(first) = b.def_of::<vector::ExtractStridedSliceOp>(b[op].operands()[0]) else { return false };
        if [op, first].iter().any(|o| b.ints(*o, "strides").iter().any(|s| *s != 1)) {
            return false;
        }
        let (o1, s1, o2, s2) = (b.ints(first, "offsets"), b.ints(first, "sizes"), b.ints(op, "offsets"), b.ints(op, "sizes"));
        let src = b[first].operands()[0];
        let Some(shape) = b[src].ty.shape().map(|d| d.iter().map(|x| if let mlirformat::Dim::Static(n) | mlirformat::Dim::Scalable(n) = x { *n } else { 0 }).collect::<Vec<i64>>()) else { return false };
        let rank = o1.len().max(o2.len());
        let offsets: Vec<i64> = (0..rank).map(|i| o1.get(i).copied().unwrap_or(0) + o2.get(i).copied().unwrap_or(0)).collect();
        let sizes: Vec<i64> = (0..rank).map(|i| s2.get(i).or(s1.get(i)).copied().unwrap_or(shape[i])).collect();
        let rt = b.result_ty(op);
        let st = b[src].ty.clone();
        rw.replace_by(op, vector::ExtractStridedSliceOp { source: src, offsets: Attribute::int_array(&offsets), sizes: Attribute::int_array(&sizes), strides: Attribute::int_array(&vec![1; rank]), source_ty: st, result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_create_mask_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cm) = b.def_of::<vector::CreateMaskOp>(b[op].operands()[0]) else { return false };
        if b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let sizes = b[cm].operands();
        let offsets = b.ints(op, "offsets");
        let n = offsets.len().min(b.ints(op, "sizes").len()).min(sizes.len());
        let rt = b.result_ty(op);
        rw.set_before(op);
        let mut new = Vec::new();
        for i in 0..n {
            let ty = rw.body[sizes[i]].ty.clone();
            let c = rw.emit(arith::Constant { value: Attribute::Int { lit: alloc::format!("{}", offsets[i]).into(), ty: Some(ty.clone()) }, result: ty.clone(), ..Default::default() });
            let cv = rw.body[c].results[0];
            let s = rw.emit(arith::SubI { lhs: sizes[i], rhs: cv, result: ty, ..Default::default() });
            new.push(rw.body[s].results[0]);
        }
        new.extend(&sizes[n..]);
        { let o_: &[ValueId] = &new; rw.replace_by(op, vector::CreateMaskOp { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt, ..Default::default() }) };
        true
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_constant_mask_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cm) = b.def_of::<vector::ConstantMaskOp>(b[op].operands()[0]) else { return false };
        if b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let dims = b.dense_array(cm, "mask_dim_sizes");
        let (offsets, sizes) = (b.ints(op, "offsets"), b.ints(op, "sizes"));
        let mut new: Vec<i64> = dims.iter().zip(offsets.iter().zip(&sizes)).map(|(m, (o, s))| 0.max((o + s).min(*m) - o)).collect();
        new.extend(&dims[new.len()..]);
        if new.contains(&0) {
            new = vec![0; dims.len()];
        }
        let rt = b.result_ty(op);
        rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&new), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(bc) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let src = b[bc].operands()[0];
        let (ss, ssc) = vshape(&b[src].ty).unwrap_or_default();
        let rt = b.result_ty(op);
        let Some((ds, _)) = vshape(&rt) else { return false };
        let diff = ds.len() - ss.len();
        let needs = (0..ss.len()).any(|i| ss[i] != 1 && ss[i] != ds[i + diff]);
        let mut source = src;
        if needs {
            let mut offsets: Vec<i64> = b.ints(op, "offsets").into_iter().skip(diff).collect();
            let mut sizes: Vec<i64> = b.ints(op, "sizes").into_iter().skip(diff).collect();
            let st: Vec<i64> = b.ints(op, "strides").into_iter().skip(diff).collect();
            for i in 0..ss.len() {
                if ss[i] == 1 {
                    offsets[i] = 0;
                    sizes[i] = 1;
                }
            }
            let mut shape = ss.clone();
            shape[..sizes.len()].copy_from_slice(&sizes);
            let t = Type::vector(&shape, &ssc, elem(&b[src].ty).clone());
            rw.set_before(op);
            let o = rw.emit(vector::ExtractStridedSliceOp { source: src, offsets: Attribute::int_array(&offsets), sizes: Attribute::int_array(&sizes), strides: Attribute::int_array(&st), source_ty: rw.body[src].ty.clone(), result: t, ..Default::default() });
            source = rw.body[o].results[0];
        }
        rw.replace_broadcast(op, source, rt)
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn strided_slice_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = splat_source(b, b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        rw.replace_broadcast(op, s, rt)
    }

    #[rewrite(vector::ExtractStridedSliceOp)]
    fn contiguous_extract_strided_slice_to_extract<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        if b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let src = b[op].operands()[0];
        let Some((ss, ssc)) = vshape(&b[src].ty) else { return false };
        if ssc.contains(&true) || ss.is_empty() {
            return false;
        }
        let sizes = b.ints(op, "sizes");
        let mut n = sizes.len();
        while n > 0 && sizes[n - 1] == ss[n - 1] {
            n -= 1;
        }
        if n == 0 || (n == ss.len() && sizes.len() == ss.len()) || sizes[..n].iter().any(|s| *s != 1) {
            return false;
        }
        while n + 1 < sizes.len() && sizes[n] == 1 {
            n += 1;
        }
        let offsets = b.ints(op, "offsets");
        let rt = b.result_ty(op);
        rw.set_before(op);
        let x = rw.vextract(src, &offsets[..n]);
        rw.replace_shape_cast(op, x, rt)
    }
