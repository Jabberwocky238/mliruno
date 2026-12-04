
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::ExtractOp)]
    fn extract_op_from_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(def) = b.def_op(b[op].operands()[0]).filter(|d| b.broadcast_like(*d)) else { return false };
        let rt = b.result_ty(op);
        if vrank(&rt).is_none() {
            return false;
        }
        let src = b[def].operands()[0];
        if !broadcastable(&b[src].ty, &rt) {
            return false;
        }
        rw.replace_broadcast(op, src, rt)
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_op_from_create_mask<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cm) = b.def_of::<vector::CreateMaskOp>(b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        if vrank(&rt).is_none() {
            return false;
        }
        let operands = b[cm].operands();
        let pos = b.static_position(op);
        let (mshape, _) = vshape(&b.result_ty(cm)).unwrap_or_default();
        let mut unknown = false;
        let mut all_false = b.mask_format(b[op].operands()[0]) == Some(false);
        let mut i = 0;
        while !all_false && i < pos.len() {
            let Some(bound) = b.def_of::<arith::Constant>(operands[i]).and_then(|c| b.const_index(b[c].results[0])) else {
                unknown = true;
                i += 1;
                continue;
            };
            if pos[i] != Dim::DYNAMIC {
                all_false |= pos[i] >= bound;
            } else if bound < mshape[i] {
                unknown = true;
            }
            i += 1;
        }
        if all_false {
            let c: Attribute = Const::splat(Scalar::Int(ApInt::new(1, 0)), rt.clone()).into();
            rw.replace_by(op, arith::Constant { value: c, result: rt, ..Default::default() });
        } else if !unknown {
            { let o_: &[ValueId] = &operands[pos.len()..]; rw.replace_by(op, vector::CreateMaskOp { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt, ..Default::default() }) };
        } else {
            return false;
        }
        true
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_op_from_constant_mask<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cm) = b.def_of::<vector::ConstantMaskOp>(b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        let pos = b.static_position(op);
        let sizes = b.dense_array(cm, "mask_dim_sizes");
        let (mshape, _) = vshape(&b.result_ty(cm)).unwrap_or_default();
        let constant = |rw: &mut crate::Rewriter<'_, 'a>, v: bool| {
            let value: Attribute = match &rt {
                Type::Shaped(_) => Const::splat(Scalar::Int(ApInt::new(1, i128::from(v))), rt.clone()).into(),
                _ => Attribute::Bool(v),
            };
            rw.replace_by(op, arith::Constant { value, result: rt.clone(), ..Default::default() });
        };
        for (i, p) in pos.iter().enumerate() {
            if *p == Dim::DYNAMIC {
                if sizes[i] == mshape[i] {
                    continue;
                }
                return false;
            }
            if *p >= sizes[i] {
                constant(rw, false);
                return true;
            }
        }
        if vrank(&rt).is_some() {
            let inner = sizes[pos.len()..].to_vec();
            rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&inner), result: rt, ..Default::default() });
        } else {
            constant(rw, true);
        }
        true
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_to_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b.result_ty(op);
        let (Some(n), Some(m)) = (vshape(&rt).map(|(s, _)| s.iter().product::<i64>()), vshape(&b.operand_ty(op, 0)).map(|(s, _)| s.iter().product::<i64>())) else { return false };
        if vrank(&rt).is_none() || n != m {
            return false;
        }
        if !b.mixed_position(op).iter().all(|p| *p == Ok(0) || p.err().is_some_and(|v| b.ofr_int(mlirformat::interfaces::types::Ofr::V(v)) == Some(0))) {
            return false;
        }
        let src = b[op].operands()[0];
        rw.replace_by(op, vector::ShapeCastOp { source: src, source_ty: rw.body[src].ty.clone(), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::ExtractOp)]
    fn fold_extract_from_insert_unit_dim<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        if b.has_dynamic_position(op) {
            return false;
        }
        let Some(ins) = b.def_of::<vector::InsertOp>(b[op].operands()[0]) else { return false };
        if b.has_dynamic_position(ins) {
            return false;
        }
        let (ep, ip) = (b.static_position(op), b.static_position(ins));
        if ep.len() >= ip.len() || ep[..] != ip[..ep.len()] {
            return false;
        }
        let Some((ss, _)) = vshape(&b.operand_ty(op, 0)) else { return false };
        if ss[ep.len()..].iter().any(|d| *d != 1) {
            return false;
        }
        let value = b[ins].operands()[0];
        let rt = b.result_ty(op);
        if vrank(&b[value].ty).is_some() { rw.replace_shape_cast(op, value, rt) } else { rw.replace_broadcast(op, value, rt) }
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_from_shape_cast_to_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(sc) = b.def_of::<vector::ShapeCastOp>(b[op].operands()[0]) else { return false };
        let rt = b.result_ty(op);
        let (Some((ts, _)), Some((ss, _))) = (vshape(&rt), vshape(&b.operand_ty(sc, 0))) else { return false };
        if ts.iter().product::<i64>() != ss.iter().product::<i64>() {
            return false;
        }
        let s = b[sc].operands()[0];
        rw.replace_shape_cast(op, s, rt)
    }

    #[rewrite(vector::ExtractOp)]
    fn extract_from_from_elements<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        if b.has_dynamic_position(op) {
            return false;
        }
        let rt = b.result_ty(op);
        let Some((rs, rsc)) = vshape(&rt) else { return false };
        let Some(fe) = b.def_of::<vector::FromElementsOp>(b[op].operands()[0]) else { return false };
        let Some((is, isc)) = vshape(&b.result_ty(fe)) else { return false };
        if rsc.contains(&true) || isc.contains(&true) {
            return false;
        }
        let mut first = b.static_position(op);
        first.extend(core::iter::repeat_n(0, rs.len()));
        let flat = linearize(&first, &strides(&is)) as usize;
        let n: i64 = rs.iter().product();
        let elems = b[fe].operands()[flat..flat + n as usize].to_vec();
        { let o_: &[ValueId] = &elems; rw.replace_by(op, vector::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: rw.body.types(&o_[0..]), dest: rt, ..Default::default() }) };
        true
    }
