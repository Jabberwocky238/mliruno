
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(cf::CondBr)]
    fn simplify_const_cond_branch_pred<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::CondBr<'a>) -> bool {
        let b = &*rw.body;
        let Some(c) = b.constant_of(b[op].operands()[0]).and_then(|a| Const::try_from(&a).ok()).and_then(|c| c.as_int()) else { return false };
        let i = usize::from(c.is_zero());
        let (dest, operands) = (b[op].successors()[i], b.succ_operands(op, i));
        rw.br(op, dest, &operands)
    }

    #[rewrite(cf::CondBr)]
    fn simplify_pass_through_cond_branch<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: cf::CondBr<'a>) -> bool {
        let b = &*rw.body;
        let (t, f) = (b[op].successors()[0], b[op].successors()[1]);
        let (to, fo) = (b.succ_operands(op, 0), b.succ_operands(op, 1));
        let ct = b.collapse_branch(t, &to);
        let cf = b.collapse_branch(f, &fo);
        if ct.is_none() && cf.is_none() {
            return false;
        }
        let (t, to) = ct.unwrap_or((t, to));
        let (f, fo) = cf.unwrap_or((f, fo));
        let cond = b[op].operands()[0];
        let (tt, ft) = (b.types(&to), b.types(&fo));
        rw.replace_by(op, cf::CondBr { true_dest: t, true_dest_operands: to.to_vec(), false_dest: f, false_dest_operands: fo.to_vec(), true_types: tt, false_types: ft, condition: cond, ..c });
        true
    }

    #[rewrite(cf::CondBr)]
    fn simplify_cond_branch_identical_successors<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::CondBr<'a>) -> bool {
        let b = &*rw.body;
        let dest = b[op].successors()[0];
        if dest != b[op].successors()[1] {
            return false;
        }
        let (to, fo) = (b.succ_operands(op, 0), b.succ_operands(op, 1));
        if to == fo {
            return rw.br(op, dest, &to);
        }
        if b.unique_predecessor(dest) != b[op].parent {
            return false;
        }
        let cond = b[op].operands()[0];
        rw.set_before(op);
        let mut merged = Vec::new();
        for (x, y) in to.into_iter().zip(fo) {
            if x == y {
                merged.push(x);
                continue;
            }
            let ty = rw.body[x].ty.clone();
            let s = rw.emit(arith::Select { condition: cond, true_value: x, false_value: y, condition_ty: rw.body[cond].ty.clone(), result: ty, ..Default::default() });
            merged.push(rw.body[s].results[0]);
        }
        rw.br(op, dest, &merged)
    }

    #[rewrite(cf::CondBr)]
    fn simplify_cond_branch_from_cond_branch_on_same_condition<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::CondBr<'a>) -> bool {
        let b = &*rw.body;
        let current = b[op].parent.expect("placed");
        let Some(pred) = b.single_predecessor(current) else { return false };
        let Some(pb) = b.terminator(pred).filter(|t| b[*t].is::<cf::CondBr>()) else { return false };
        if b[pb].operands()[0] != b[op].operands()[0] {
            return false;
        }
        let i = usize::from(b[pb].successors()[0] != current);
        let (dest, operands) = (b[op].successors()[i], b.succ_operands(op, i));
        rw.br(op, dest, &operands)
    }

    #[rewrite(cf::CondBr)]
    fn cond_branch_truth_propagation<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::CondBr<'a>) -> bool {
        let mut replaced = false;
        let cond = rw.body[op].operands()[0];
        for (i, value) in [(0, true), (1, false)] {
            let dest = rw.body[op].successors()[i];
            if rw.body.single_predecessor(dest).is_none() {
                continue;
            }
            let mut constant = None;
            for u in rw.body[cond].uses.clone().into_iter().rev() {
                if rw.body[u.op].parent != Some(dest) {
                    continue;
                }
                replaced = true;
                let c = match constant {
                    Some(c) => c,
                    None => {
                        rw.set_before(op);
                        let c = rw.emit(arith::Constant { value: Attribute::Bool(value), result: Type::I1, ..Default::default() });
                        let v = rw.body[c].results[0];
                        constant = Some(v);
                        v
                    }
                };
                rw.modify(u.op, |b| b.set_operand(u.op, u.index as usize, c));
            }
        }
        replaced
    }

    #[rewrite(cf::CondBr)]
    fn drop_unreachable_cond_branch<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::CondBr<'a>) -> bool {
        let b = &*rw.body;
        let (t, f) = (b[op].successors()[0], b[op].successors()[1]);
        let unreachable = |blk: BlockId| b.len_ops(blk) == 1 && b.terminator(blk).is_some_and(|o| b[o].is::<mlirformat::ub::UnreachableOp>());
        if unreachable(t) {
            let operands = b.succ_operands(op, 1);
            return rw.br(op, f, &operands);
        }
        if unreachable(f) {
            let operands = b.succ_operands(op, 0);
            return rw.br(op, t, &operands);
        }
        false
    }
