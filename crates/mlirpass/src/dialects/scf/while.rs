
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(scf_hand::While)]
    fn while_condition_truth<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::While<'a>) -> bool {
        let b = &*rw.body;
        let Some(term) = b.region_terminator(op, 0) else { return false };
        let cond = b[term].operands()[0];
        let after = b.entry(op, 1).expect("after");
        let pairs: Vec<_> = b[term].operands()[1..].iter().zip(&b[after].args).map(|(a, x)| (*a, *x)).collect();
        let mut constant = None;
        let mut replaced = false;
        for (yielded, arg) in pairs {
            if yielded == cond && !rw.body[arg].uses.is_empty() {
                let c = match constant {
                    Some(c) => c,
                    None => {
                        rw.set_before(op);
                        let ty = rw.body[cond].ty.clone();
                        let c = rw.emit(arith::Constant { value: Attribute::Bool(true), result: ty, ..Default::default() });
                        let c = rw.body[c].results[0];
                        constant = Some(c);
                        c
                    }
                };
                rw.replace_all_uses(arg, c);
                replaced = true;
            }
        }
        replaced
    }

    #[rewrite(scf_hand::While)]
    fn while_cmp_cond<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::While<'a>) -> bool {
        let b = &*rw.body;
        let Some(term) = b.region_terminator(op, 0) else { return false };
        let Some(cmp) = b.def_of::<arith::CmpI>(b[term].operands()[0]) else { return false };
        let after = b.entry(op, 1).expect("after");
        let pairs: Vec<_> = b[term].operands()[1..].iter().zip(&b[after].args).map(|(a, x)| (*a, *x)).collect();
        let pred = b[cmp].get("predicate");
        let mut changed = false;
        for (yielded, arg) in pairs {
            for idx in 0..2 {
                if yielded != rw.body[cmp].operands()[idx] {
                    continue;
                }
                for u in rw.body[arg].uses.clone().into_iter().rev() {
                    let cmp2 = u.op;
                    if !rw.body[cmp2].is::<arith::CmpI>() || rw.body[cmp2].parent.is_none() {
                        continue;
                    }
                    if rw.body[cmp2].operands()[1 - idx] != rw.body[cmp].operands()[1 - idx] {
                        continue;
                    }
                    let (p1, p2) = (int_of(pred.as_ref()), int_of(rw.body[cmp2].get("predicate").as_ref()));
                    let same = if p1 == p2 {
                        true
                    } else if p2.zip(p1).is_some_and(|(x, y)| x == invert(y)) {
                        false
                    } else {
                        continue;
                    };
                    rw.replace_by(cmp2, arith::Constant { value: Attribute::Bool(same), result: Type::I1, ..Default::default() });
                    changed = true;
                }
            }
        }
        changed
    }

    #[rewrite(scf_hand::While)]
    fn while_op_align_before_args<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::While<'a>) -> bool {
        align_before_args(rw, op)
    }

    #[rewrite(scf_hand::While)]
    fn while_move_if_down<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::While<'a>) -> bool {
        while_move_if_down(rw, op)
    }
