
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::CastOp)]
    fn non_narrowing_casts_optimization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::CastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<tosa::CastOp>(b[op].operands()[0]) else { return false };
        let src = b[inner].operands()[0];
        let (i, m, o) = (b[src].ty.element_type(), b[b[inner].results[0]].ty.element_type(), b[b[op].results[0]].ty.element_type());
        let Some([ik, mk, ok]) = [i, m, o].map(CastKind::of).into_iter().collect::<Option<Vec<_>>>().and_then(|v| <[CastKind; 3]>::try_from(v).ok()) else { return false };
        if !CastKind::allowed(ik, ok) || ik.narrows_to(mk) {
            return false;
        }
        let ty = b[b[op].results[0]].ty.clone();
        rw.replace_by(op, tosa::CastOp { input: src, input_ty: rw.body[src].ty.clone(), output: ty, ..Default::default() });
        true
    }

    #[rewrite(tosa::CastOp)]
    fn cancelling_block_scaled_casts_optimization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::CastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<tosa::CastOp>(b[op].operands()[0]) else { return false };
        let src = b[inner].operands()[0];
        let block_scaled = matches!(b[src].ty.element_type(), Type::Extended(e) if e.name == "tosa.block_scaled");
        if !block_scaled || b[src].ty != b[b[op].results[0]].ty || *b[b[inner].results[0]].ty.element_type() != Type::Float(FloatKind::F32) {
            return false;
        }
        rw.replace_op(op, &[src]);
        true
    }
