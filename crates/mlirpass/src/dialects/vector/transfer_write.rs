
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::TransferWriteOp)]
    fn fold_waw<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::TransferWriteOp<'a>) -> bool {
        let b = &*rw.body;
        let base = b[op].operands()[1];
        if !matches!(&b[base].ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some()) {
            return false;
        }
        let mut target = op;
        let mut w = b.def_of::<vector::TransferWriteOp>(base);
        while let Some(def) = w {
            let same = b.transfer_indices(def) == b.transfer_indices(op) && b.transfer_mask(def) == b.transfer_mask(op) && b.operand_ty(def, 0) == b.operand_ty(op, 0) && b[def].get("permutation_map") == b[op].get("permutation_map");
            if same {
                let nb = b[def].operands()[1];
                rw.modify(target, |b| b.set_operand(target, 1, nb));
                return true;
            }
            if !b.disjoint_transfers(def, op) || b[b[def].results[0]].uses.len() != 1 {
                break;
            }
            target = def;
            w = b.def_of::<vector::TransferWriteOp>(b[def].operands()[1]);
        }
        false
    }
