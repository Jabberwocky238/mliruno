
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::ScatterOp)]
    fn scatter_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ScatterOp<'a>) -> bool {
        let b = &*rw.body;
        let base = b[op].operands()[0];
        let memref = matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef);
        let tensor = matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some());
        if !memref && !tensor {
            return false;
        }
        let n = b[op].operands().len();
        if b.mask_format(b[op].operands()[n - 2]) != Some(false) {
            return false;
        }
        if memref {
            rw.erase_op(op);
        } else {
            rw.replace_op(op, &[base]);
        }
        true
    }

    #[rewrite(vector::ScatterOp)]
    fn fold_contiguous_scatter<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ScatterOp<'a>) -> bool {
        let b = &*rw.body;
        let base = b[op].operands()[0];
        if !matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef) {
            return false;
        }
        let n = b[op].operands().len();
        if !zero_based_seq(b, b[op].operands()[n - 3]) {
            return false;
        }
        let mut operands = b[op].operands()[..n - 3].to_vec();
        operands.extend(&b[op].operands()[n - 2..]);
        { let o_: &[ValueId] = &operands; rw.replace_by(op, vector::MaskedStoreOp { base: o_[0], indices: o_[1..o_.len() - 2].to_vec(), mask: o_[o_.len() - 2], value_to_store: o_[o_.len() - 1], base_ty: rw.body[o_[0]].ty.clone(), indices_ty: Type::Index, mask_ty: rw.body[o_[o_.len() - 2]].ty.clone(), value_to_store_ty: rw.body[o_[o_.len() - 1]].ty.clone(), ..Default::default() }) };
        true
    }
