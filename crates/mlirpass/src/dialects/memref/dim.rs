
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::DimOp)]
    fn dim_of_mem_ref_reshape<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(reshape) = b.def_of::<memref::ReshapeOp>(b[op].operands()[0]) else { return false };
        let idx = b[op].operands()[1];
        let rblock = b[reshape].parent;
        let idx_block = match b[idx].def {
            Def::Result(d, _) => b[d].parent,
            Def::Arg(blk, _) => Some(blk),
        };
        if idx_block == rblock {
            if let Some(d) = b.def_op(idx) && b.is_before(reshape, d) {
                return false;
            }
        } else if b[op].parent != rblock {
            let (Some(ib), Some(rb)) = (idx_block, rblock) else { return false };
            let (Some(ir), Some(mut r)) = (b[ib].parent, b[rb].parent) else { return false };
            let mut ancestor = false;
            while let Some(up) = b[b[r].parent].parent.and_then(|blk| b[blk].parent) {
                if up == ir {
                    ancestor = true;
                    break;
                }
                r = up;
            }
            if !ancestor {
                return false;
            }
        }
        let shape = b[reshape].operands()[1];
        let elem = b[shape].ty.element_type().clone();
        let ty = b[b[op].results[0]].ty.clone();
        rw.set_after(reshape);
        let load = rw.emit(memref::LoadOp { memref: shape, indices: alloc::vec![idx], memref_ty: rw.body[shape].ty.clone(), indices_ty: Type::Index, result: elem.clone(), ..Default::default() });
        let mut v = rw.body[load].results[0];
        if elem != ty {
            let c = rw.emit(arith::IndexCast { input: v, in_ty: rw.body[v].ty.clone(), out: ty, ..Default::default() });
            v = rw.body[c].results[0];
        }
        rw.replace_op(op, &[v]);
        true
    }
