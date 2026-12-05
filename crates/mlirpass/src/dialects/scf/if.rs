
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(scf_hand::If)]
    fn convert_trivial_if_to_select<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::If<'a>) -> bool {
        let b = &*rw.body;
        if b[op].results.is_empty() {
            return false;
        }
        let cond = b[op].operands()[0];
        let (tr, er) = (b[op].regions()[0], b[op].regions()[1]);
        let (Some(ty), Some(ey)) = (b.region_terminator(op, 0), b.region_terminator(op, 1)) else { return false };
        let (targs, eargs) = (b[ty].operands(), b[ey].operands());
        let in_region = |v: ValueId, r: RegionId| b.value_block(v).and_then(|blk| b[blk].parent) == Some(r);
        let non_hoistable: Vec<Type> = targs.iter().zip(&eargs).filter(|(t, e)| in_region(**t, tr) || in_region(**e, er)).map(|(t, _)| b[*t].ty.clone()).collect();
        if non_hoistable.len() == b[op].results.len() {
            return false;
        }
        rw.set_before(op);
        let new = { let __region_then_region = rw.new_region(); let __region_else_region = rw.new_region(); rw.emit_with(alloc::boxed::Box::new(scf_hand::If { condition: cond, then_region: __region_then_region, else_region: __region_else_region, condition_ty: Type::I1, results: (non_hoistable).to_vec(), ..Default::default() }), |body, n| {
            body.add_region(n);
            body.add_region(n);
        }) };
        let (nt, ne) = (rw.body[new].regions()[0], rw.body[new].regions()[1]);
        rw.take_body(nt, tr);
        rw.take_body(ne, er);
        let mut results = Vec::new();
        let (mut ty_vals, mut fy_vals) = (Vec::new(), Vec::new());
        rw.set_before(new);
        for (t, e) in targs.into_iter().zip(eargs) {
            let ib = &*rw.body;
            let inr = |v: ValueId, r: RegionId| ib.value_block(v).and_then(|blk| ib[blk].parent) == Some(r);
            if inr(t, nt) || inr(e, ne) {
                results.push(rw.body[new].results[ty_vals.len()]);
                ty_vals.push(t);
                fy_vals.push(e);
            } else if t == e {
                results.push(t);
            } else {
                let tyv = rw.body[t].ty.clone();
                let s = rw.emit(arith::Select { condition: cond, true_value: t, false_value: e, condition_ty: rw.body[cond].ty.clone(), result: tyv, ..Default::default() });
                results.push(rw.body[s].results[0]);
            }
        }
        let (tblk, eblk) = (rw.body.entry(new, 0).expect("then"), rw.body.entry(new, 1).expect("else"));
        let (old_ty, old_ey) = (rw.body.last_op(tblk).expect("yield"), rw.body.last_op(eblk).expect("yield"));
        rw.set_end(tblk);
        { let o_: &[ValueId] = &ty_vals; rw.replace_by(old_ty, scf::YieldOp { results: o_[0..].to_vec(), results_ty: rw.body.types(&o_[0..]), ..Default::default() }) };
        rw.set_end(eblk);
        { let o_: &[ValueId] = &fy_vals; rw.replace_by(old_ey, scf::YieldOp { results: o_[0..].to_vec(), results_ty: rw.body.types(&o_[0..]), ..Default::default() }) };
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(scf_hand::If)]
    fn condition_propagation<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::If<'a>) -> bool {
        let b = &*rw.body;
        let cond = b[op].operands()[0];
        if b.constant_of(cond).is_some() {
            return false;
        }
        let (tr, er) = (b[op].regions()[0], b[op].regions()[1]);
        let mut changed = false;
        let (mut t_const, mut f_const) = (None, None);
        for u in rw.body[cond].uses.clone().into_iter().rev() {
            let Some(r) = rw.body.op_region(u.op) else { continue };
            let side = if rw.body.region_encloses(tr, r) {
                Some(true)
            } else if rw.body.region_encloses(er, r) {
                Some(false)
            } else {
                None
            };
            let Some(v) = side else { continue };
            changed = true;
            let slot = if v { &mut t_const } else { &mut f_const };
            let c = match *slot {
                Some(c) => c,
                None => {
                    rw.set_before(op);
                    let c = rw.emit(arith::Constant { value: Attribute::Bool(v), result: Type::I1, ..Default::default() });
                    let c = rw.body[c].results[0];
                    *slot = Some(c);
                    c
                }
            };
            rw.modify(u.op, |body| body.set_operand(u.op, u.index as usize, c));
        }
        changed
    }

    #[rewrite(scf_hand::If)]
    fn replace_if_yield_with_condition_or_value<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::If<'a>) -> bool {
        let b = &*rw.body;
        if b[op].results.is_empty() {
            return false;
        }
        let (Some(ty), Some(ey)) = (b.region_terminator(op, 0), b.region_terminator(op, 1)) else { return false };
        let triples: Vec<_> = b[ty].operands().iter().zip(&b[ey].operands()).zip(&b[op].results).map(|((t, e), r)| (*t, *e, *r)).collect();
        let cond = b[op].operands()[0];
        rw.set_before(op);
        let mut changed = false;
        for (t, e, r) in triples {
            if t == e {
                if !rw.body[r].uses.is_empty() {
                    rw.body.replace_all_uses(r, t);
                    changed = true;
                }
                continue;
            }
            let (Some(Attribute::Bool(tv)), Some(Attribute::Bool(fv))) = (rw.body.constant_of(t), rw.body.constant_of(e)) else { continue };
            if !tv && fv && !rw.body[r].uses.is_empty() {
                let Some(one) = rw.body.materialize(rw.body.def_op(t).expect("constant"), &Attribute::Bool(true), &Type::I1) else { continue };
                let c = rw.emit_box(one);
                let c = rw.body[c].results[0];
                let x = rw.emit(arith::XOrI { lhs: cond, rhs: c, result: Type::I1, ..Default::default() });
                let x = rw.body[x].results[0];
                rw.body.replace_all_uses(r, x);
                changed = true;
            }
            if tv && !fv && !rw.body[r].uses.is_empty() {
                rw.body.replace_all_uses(r, cond);
                changed = true;
            }
        }
        changed
    }

    #[rewrite(scf_hand::If)]
    fn combine_ifs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::If<'a>) -> bool {
        combine_ifs(rw, op)
    }

    #[rewrite(scf_hand::If)]
    fn remove_empty_else_branch<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::If<'a>) -> bool {
        let b = &*rw.body;
        if !b[op].results.is_empty() {
            return false;
        }
        let Some(eb) = b.entry(op, 1) else { return false };
        if b.len_ops(eb) != 1 {
            return false;
        }
        let tr = b[op].regions()[0];
        let ins = b[op].operands();
        rw.set_before(op);
        let new = rw.remake(op, &ins, &[]);
        let nt = rw.body[new].regions()[0];
        rw.inline_region_before(tr, nt, None);
        rw.erase_op(op);
        true
    }

    #[rewrite(scf_hand::If)]
    fn combine_nested_ifs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::If<'a>) -> bool {
        combine_nested_ifs(rw, op)
    }
