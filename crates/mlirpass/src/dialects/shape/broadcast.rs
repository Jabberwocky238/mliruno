
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(shape::BroadcastOp)]
    fn broadcast_concretize_result_type<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::BroadcastOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b[b[op].results[0]].ty.clone();
        if rt.dims().and_then(|d| d.first().copied()) != Some(Dim::DYNAMIC) || !matches!(rt, Type::Shaped(_)) {
            return false;
        }
        let mut max = 0;
        for v in &b[op].operands() {
            if let (Type::Shaped(_), Some(d)) = (&b[*v].ty, b[*v].ty.dims()) {
                if d[0] == Dim::DYNAMIC {
                    return false;
                }
                max = max.max(d[0]);
            }
        }
        let ops = b[op].operands();
        rw.set_before(op);
        let ot = rw.body.types(&ops);
        let n = rw.put(shape::BroadcastOp { shapes: ops.to_vec(), shapes_ty: ot, result: Type::tensor(&[max], Type::Index), ..Default::default() });
        rw.replace_by(op, tensor::CastOp { source: n, source_ty: rw.body[n].ty.clone(), dest: rt, ..Default::default() });
        true
    }

    #[rewrite(shape::BroadcastOp)]
    fn broadcast_fold_constant_operands<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::BroadcastOp<'a>) -> bool {
        let b = &*rw.body;
        let mut folded: Vec<i64> = Vec::new();
        let mut kept = Vec::new();
        for v in &b[op].operands() {
            if let Some(s) = b.def_of::<shape::ConstShapeOp>(*v).and_then(|c| b[c].get("shape")).as_ref().and_then(Shp::ints)
                && let Some(n) = crate::patterns::Broadcast::shape(&folded, &s)
            {
                folded = n;
                continue;
            }
            kept.push(*v);
        }
        if b[op].operands().len() - kept.len() < 2 {
            return false;
        }
        let rt = b[b[op].results[0]].ty.clone();
        rw.set_before(op);
        let c = rw.put(shape::ConstShapeOp { shape: Shp::index_tensor(&folded), result: Type::tensor(&[folded.len() as i64], Type::Index), ..Default::default() });
        kept.push(c);
        { let o_: &[ValueId] = &kept; rw.replace_by(op, shape::BroadcastOp { shapes: o_[0..].to_vec(), shapes_ty: rw.body.types(&o_[0..]), result: rt, ..Default::default() }) };
        true
    }

    #[rewrite(shape::BroadcastOp)]
    fn broadcast_forward_single_operand<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::BroadcastOp<'a>) -> bool {
        let b = &*rw.body;
        let [mut v] = b[op].operands()[..] else { return false };
        let rt = b[b[op].results[0]].ty.clone();
        if b[v].ty != rt {
            rw.set_before(op);
            let vt = rw.body[v].ty.clone();
            v = if Shp::is(&rt, "shape") { rw.put(shape::FromExtentTensorOp { input: v, input_ty: vt, result: rt, ..Default::default() }) } else { rw.put(tensor::CastOp { source: v, source_ty: vt, dest: rt, ..Default::default() }) };
        }
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(shape::BroadcastOp)]
    fn skip_lossy_casts_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::BroadcastOp<'a>) -> bool {
        rw.skip_lossy_casts(op)
    }

    #[rewrite(shape::BroadcastOp)]
    fn remove_duplicate_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::BroadcastOp<'a>) -> bool {
        rw.remove_duplicate_operands(op)
    }

    #[rewrite(shape::BroadcastOp)]
    fn remove_empty_shape_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::BroadcastOp<'a>) -> bool {
        rw.remove_empty_shape_operands(op)
    }
