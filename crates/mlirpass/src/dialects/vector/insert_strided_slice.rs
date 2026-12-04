
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::InsertStridedSliceOp)]
    fn fold_insert_strided_slice_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let dst = b[op].operands()[1];
        let Some(s) = splat_source(b, b[op].operands()[0]) else { return false };
        if splat_source(b, dst) != Some(s) {
            return false;
        }
        rw.replace_op(op, &[dst]);
        true
    }

    #[rewrite(vector::InsertStridedSliceOp)]
    fn fold_insert_strided_slice_of_extract<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(es) = b.def_of::<vector::ExtractStridedSliceOp>(b[op].operands()[0]) else { return false };
        let dst = b[op].operands()[1];
        if b[es].operands()[0] != dst || b[es].get("strides") != b[op].get("strides") || b[es].get("offsets") != b[op].get("offsets") {
            return false;
        }
        rw.replace_op(op, &[dst]);
        true
    }

    #[rewrite(vector::InsertStridedSliceOp)]
    fn insert_strided_slice_constant_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertStridedSliceOp<'a>) -> bool {
        let b = &*rw.body;
        let (src, dst) = (b[op].operands()[0], b[op].operands()[1]);
        let (Some(da), Some(sa)) = (b.constant_of(dst), b.constant_of(src)) else { return false };
        let dt = b[dst].ty.clone();
        let Some((ds, dsc)) = vshape(&dt) else { return false };
        if dsc.contains(&true) {
            return false;
        }
        let dn: i64 = ds.iter().product();
        if dn > 256 && b[dst].uses.len() != 1 {
            return false;
        }
        if da.is_poison() || sa.is_poison() || b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let (Ok(dc), Ok(sc)) = (Const::try_from(&da), Const::try_from(&sa)) else { return false };
        let Some((ss, _)) = vshape(&b[src].ty) else { return false };
        let rank_diff = ds.len() - ss.len();
        let offsets = b.ints(op, "offsets");
        let dst_st = strides(&ds);
        let mut values: Vec<Scalar> = (0..dn as usize).map(|i| dc.values[if dc.is_splat() { 0 } else { i }]).collect();
        let sn: i64 = ss.iter().product();
        let mut pos = offsets.clone();
        let mut k = 0usize;
        loop {
            values[linearize(&pos, &dst_st) as usize] = sc.values[if sc.is_splat() { 0 } else { k }];
            k += 1;
            if k as i64 >= sn {
                break;
            }
            let mut d = pos.len();
            loop {
                if d == rank_diff {
                    break;
                }
                d -= 1;
                pos[d] += 1;
                if pos[d] < ss[d - rank_diff] + offsets[d] {
                    break;
                }
                pos[d] = offsets[d];
            }
        }
        let c: Attribute = Const { ty: dt.clone(), values, elements: true }.into();
        rw.replace_by(op, arith::Constant { value: c, result: dt, ..Default::default() });
        true
    }
