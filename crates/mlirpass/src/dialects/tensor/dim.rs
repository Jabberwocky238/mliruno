
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::DimOp)]
    fn dim_of_cast_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cast) = b.def_of::<tensor::CastOp>(b[op].operands()[0]) else { return false };
        let (src, i) = (b[cast].operands()[0], b[op].operands()[1]);
        rw.replace_by(op, tensor::DimOp { source: src, index: i, source_ty: rw.body[src].ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() });
        true
    }

    #[rewrite(tensor::DimOp)]
    fn dim_of_dest_style_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let (Some(d), crate::Def::Result(_, k)) = (b.def_op(src), b[src].def) else { return false };
        let Some(inits) = b.dps_inits(d) else { return false };
        let Some(&init) = b[d].operands().get(inits.start + k as usize) else { return false };
        rw.modify(op, |b| b.set_operand(op, 0, init));
        true
    }

    #[rewrite(tensor::DimOp)]
    fn dim_of_reshape_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(r) = b.def_of::<tensor::ReshapeOp>(b[op].operands()[0]) else { return false };
        let (shape, i) = (b[r].operands()[1], b[op].operands()[1]);
        let elem = b[shape].ty.element_type().clone();
        rw.set_after(op);
        let mut v = rw.put(tensor::ExtractOp { tensor: shape, indices: alloc::vec![i], tensor_ty: rw.body[shape].ty.clone(), indices_ty: Type::Index, result: elem.clone(), ..Default::default() });
        if elem != Type::Index {
            v = rw.put(arith::IndexCast { input: v, in_ty: elem, out: Type::Index, ..Default::default() });
        }
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(tensor::DimOp)]
    fn fold_empty_tensor_with_dim_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(i) = b.const_index(b[op].operands()[1]) else { return false };
        let Some(e) = b.def_of::<tensor::EmptyOp>(b[op].operands()[0]) else { return false };
        let dims = (b[b[e].results[0]].ty).dims().unwrap_or_default();
        if i < 0 || i as usize >= dims.len() || dims[i as usize] != Dim::DYNAMIC {
            return false;
        }
        let k = dims[..i as usize].iter().filter(|d| **d == Dim::DYNAMIC).count();
        let v = b[e].operands()[k];
        rw.replace_op(op, &[v]);
        true
    }
