
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::ShapeCastOp)]
    fn fold_shape_cast_of_from_elements<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ShapeCastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(fe) = b.def_of::<vector::FromElementsOp>(b[op].operands()[0]) else { return false };
        let elems = b[fe].operands().to_vec();
        let rt = b.result_ty(op);
        { let o_: &[ValueId] = &elems; rw.replace_by(op, vector::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: rw.body.types(&o_[0..]), dest: rt, ..Default::default() }) };
        true
    }

    #[rewrite(vector::ShapeCastOp)]
    fn shape_cast_create_mask_folder_trailing_one_dim<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ShapeCastOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let def = b.def_op(src).filter(|d| b[*d].is::<vector::CreateMaskOp>() || b[*d].is::<vector::ConstantMaskOp>());
        let Some(def) = def else { return false };
        let rt = b.result_ty(op);
        let Some((ss, ssc)) = vshape(&b[src].ty) else { return false };
        let (mut ns, mut nsc) = (ss.clone(), ssc.clone());
        while ns.last() == Some(&1) && nsc.last() == Some(&false) {
            ns.pop();
            nsc.pop();
        }
        if ns.is_empty() {
            ns = vec![*ss.last().expect("rank > 0")];
            nsc = vec![*ssc.last().expect("rank > 0")];
        }
        if Type::vector(&ns, &nsc, elem(&rt).clone()) != rt {
            return false;
        }
        let drop = ss.len() - vrank(&rt).unwrap_or(0);
        if drop == 0 {
            return false;
        }
        if b[def].is::<vector::CreateMaskOp>() {
            let ops = b[def].operands();
            if ops[ops.len() - drop..].iter().any(|o| b.def_of::<arith::Constant>(*o).is_none() || b.const_index(*o) != Some(1)) {
                return false;
            }
            { let o_: &[ValueId] = &ops[..ops.len() - drop]; rw.replace_by(op, vector::CreateMaskOp { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt, ..Default::default() }) };
        } else {
            let dims = b.dense_array(def, "mask_dim_sizes");
            if dims[dims.len() - drop..].iter().any(|d| *d != 1) {
                return false;
            }
            rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&dims[..dims.len() - drop]), result: rt, ..Default::default() });
        }
        true
    }

    #[rewrite(vector::ShapeCastOp)]
    fn shape_cast_broadcast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ShapeCastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(bc) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let src = b[bc].operands()[0];
        let rt = b.result_ty(op);
        if let Some((ss, _)) = vshape(&b[src].ty) {
            let rn: i64 = vshape(&rt).map_or(1, |s| s.0.iter().product());
            if ss.iter().product::<i64>() == rn {
                return rw.replace_shape_cast(op, src, rt);
            }
        }
        if vrank(&b[src].ty).is_none() || broadcastable(&b[src].ty, &rt) {
            return rw.replace_broadcast(op, src, rt);
        }
        false
    }
