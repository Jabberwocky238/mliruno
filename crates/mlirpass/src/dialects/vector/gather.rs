
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::GatherOp)]
    fn gather_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::GatherOp<'a>) -> bool {
        let b = &*rw.body;
        let n = b[op].operands().len();
        if b.mask_format(b[op].operands()[n - 2]) != Some(false) {
            return false;
        }
        let p = b[op].operands()[n - 1];
        rw.replace_op(op, &[p]);
        true
    }

    #[rewrite(vector::GatherOp)]
    fn fold_contiguous_gather<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::GatherOp<'a>) -> bool {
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
        let rt = b.result_ty(op);
        { let o_: &[ValueId] = &operands; rw.replace_by(op, vector::MaskedLoadOp { base: o_[0], indices: o_[1..o_.len() - 2].to_vec(), mask: o_[o_.len() - 2], pass_thru: o_[o_.len() - 1], base_ty: rw.body[o_[0]].ty.clone(), indices_ty: Type::Index, mask_ty: rw.body[o_[o_.len() - 2]].ty.clone(), pass_thru_ty: rw.body[o_[o_.len() - 1]].ty.clone(), result: rt, ..Default::default() }) };
        true
    }
