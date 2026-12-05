
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::ExtractOp)]
    fn extract_from_tensor_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cast) = b.def_of::<tensor::CastOp>(b[op].operands()[0]) else { return false };
        let src = b[cast].operands()[0];
        if Tn::ranked(&b[src].ty).is_none() {
            return false;
        }
        let mut ops = vec![src];
        ops.extend(&b[op].operands()[1..]);
        let ty = b[b[op].results[0]].ty.clone();
        { let o_: &[ValueId] = &ops; rw.replace_by(op, tensor::ExtractOp { tensor: o_[0], indices: o_[1..].to_vec(), tensor_ty: rw.body[o_[0]].ty.clone(), indices_ty: Type::Index, result: ty, ..Default::default() }) };
        true
    }

    #[rewrite(tensor::ExtractOp)]
    fn extract_element_from_index_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(ic) = b.def_of::<arith::IndexCast>(b[op].operands()[0]) else { return false };
        let input = b[ic].operands()[0];
        let elem = b[input].ty.element_type().clone();
        let mut ops = vec![input];
        ops.extend(&b[op].operands()[1..]);
        let ty = b[b[op].results[0]].ty.clone();
        rw.set_before(op);
        let e = rw.put(tensor::ExtractOp { tensor: input, indices: ops[1..].to_vec(), tensor_ty: rw.body[input].ty.clone(), indices_ty: Type::Index, result: elem, ..Default::default() });
        rw.replace_by(op, arith::IndexCast { input: e, in_ty: rw.body[e].ty.clone(), out: ty, ..Default::default() });
        true
    }

    #[rewrite(tensor::ExtractOp)]
    fn extract_from_tensor_generate<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExtractOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(g) = b.def_of::<tensor::GenerateOp>(b[op].operands()[0]) else { return false };
        if !b.would_be_trivially_dead(g) {
            return false;
        }
        let region = b[g].regions()[0];
        let block = b[region].blocks[0];
        let mut map = Mapping::default();
        for (a, i) in b[block].args.iter().zip(&b[op].operands()[1..]) {
            map.map(*a, *i);
        }
        let body_ops = b.block_ops(block);
        let (last, rest) = body_ops.split_last().expect("terminated");
        let yielded = b[*last].operands()[0];
        rw.set_before(op);
        for o in rest {
            rw.clone(*o, &mut map);
        }
        rw.replace_op(op, &[map.get(yielded)]);
        true
    }
