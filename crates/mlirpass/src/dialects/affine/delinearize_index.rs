
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(affine::AffineDelinearizeIndexOp)]
    fn cancel_delinearize_of_linearize_disjoint_exact_tail<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineDelinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(lin) = b.def_of::<affine::AffineLinearizeIndexOp>(b[op].operands()[0]) else { return false };
        if !b.disjoint(lin) {
            return false;
        }
        let ins = b.multi_index(lin);
        let (lb, db) = (b.mixed_basis(lin), b.mixed_basis(op));
        let matches = lb.iter().rev().zip(db.iter().rev()).take_while(|(a, c)| a == c).count();
        if matches == 0 {
            return false;
        }
        if matches == lb.len() && matches == db.len() && ins.len() == b[op].results.len() {
            rw.replace_op(op, &ins);
            return true;
        }
        let outer = b.has_outer_bound(op);
        rw.set_before(op);
        let nl = rw.linearize(&ins[..ins.len() - matches], &lb[..lb.len() - matches], true);
        let mut results = rw.delinearize(nl, &db[..db.len() - matches], outer);
        results.extend(&ins[ins.len() - matches..]);
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(affine::AffineDelinearizeIndexOp)]
    fn drop_unit_extent_basis<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineDelinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let padded = b.padded_basis(op);
        let n = b[op].results.len();
        let index = b[op].operands()[0];
        let unit: Vec<bool> = padded.iter().map(|o| *o != Ofr::None && b.ofr_const(*o) == Some(1)).collect();
        let new_basis: Vec<Ofr> = padded.iter().zip(&unit).filter(|(_, u)| !**u).map(|(o, _)| *o).collect();
        if new_basis.len() == n {
            return false;
        }
        rw.set_before(op);
        let mut zero = None;
        let mut repl = vec![None; n];
        for (i, u) in unit.iter().enumerate() {
            if *u {
                let ty = rw.body[index].ty.clone();
                let z = *zero.get_or_insert_with(|| rw.zero_of(&ty));
                repl[i] = Some(z);
            }
        }
        if !new_basis.is_empty() {
            let mut fresh = rw.delinearize(index, &new_basis, true).into_iter();
            for r in &mut repl {
                if r.is_none() {
                    *r = fresh.next();
                }
            }
        }
        let repl: Vec<ValueId> = repl.into_iter().map(|r| r.expect("replaced")).collect();
        rw.replace_op(op, &repl);
        true
    }

    #[rewrite(affine::AffineDelinearizeIndexOp)]
    fn split_delinearize_spanning_last_linearize_arg<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine::AffineDelinearizeIndexOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(lin) = b.def_of::<affine::AffineLinearizeIndexOp>(b[op].operands()[0]) else { return false };
        if !b.disjoint(lin) {
            return false;
        }
        let lsb = b.dense_i64(lin, "static_basis");
        let Some(&target) = lsb.last() else { return false };
        if target == i64::MIN {
            return false;
        }
        let basis = b.dense_i64(op, "static_basis");
        let (mut size, mut elems) = (1i64, 0usize);
        for e in basis.iter().rev() {
            if *e == i64::MIN {
                return false;
            }
            size *= e;
            elems += 1;
            if size > target {
                return false;
            }
            if size == target {
                break;
            }
        }
        if size < target || elems < 2 {
            return false;
        }
        let ins = b.multi_index(lin);
        let lin_dyn = b.dynamic_basis(lin);
        let lin_basis: Vec<Ofr> = { let mut d = lin_dyn.iter(); lsb[..lsb.len() - 1].iter().map(|x| if *x == i64::MIN { Ofr::V(*d.next().expect("dyn")) } else { Ofr::C(*x) }).collect() };
        let del_dyn = b.dynamic_basis(op);
        let del_basis: Vec<Ofr> = { let mut d = del_dyn.iter(); basis[..basis.len() - elems].iter().map(|x| if *x == i64::MIN { Ofr::V(*d.next().expect("dyn")) } else { Ofr::C(*x) }).collect() };
        let outer = b.has_outer_bound(op);
        let back: Vec<Ofr> = basis[basis.len() - elems..].iter().map(|x| Ofr::C(*x)).collect();
        let last = *ins.last().expect("an index");
        rw.set_before(op);
        let without = rw.linearize(&ins[..ins.len() - 1], &lin_basis, true);
        let mut results = rw.delinearize(without, &del_basis, outer);
        results.extend(rw.delinearize(last, &back, true));
        rw.replace_op(op, &results);
        true
    }
