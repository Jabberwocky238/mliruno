
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(shape::AssumingAllOp)]
    fn merge_assuming_all_ops<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::AssumingAllOp<'a>) -> bool {
        let b = &*rw.body;
        let mut ops = Vec::new();
        for v in &b[op].operands() {
            match b.def_of::<shape::AssumingAllOp>(*v) {
                Some(a) => ops.extend(b[a].operands().iter().copied()),
                None => ops.push(*v),
            }
        }
        if ops.len() == b[op].operands().len() {
            return false;
        }
        let ty = b[b[op].results[0]].ty.clone();
        { let o_: &[ValueId] = &ops; rw.replace_by(op, shape::AssumingAllOp { inputs: o_[0..].to_vec(), inputs_ty: ty.clone(), result: ty, ..Default::default() }) };
        true
    }

    #[rewrite(shape::AssumingAllOp)]
    fn assuming_all_one_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::AssumingAllOp<'a>) -> bool {
        let b = &*rw.body;
        let [v] = b[op].operands()[..] else { return false };
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(shape::AssumingAllOp)]
    fn assuming_all_of_cstr_broadcastable<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::AssumingAllOp<'a>) -> bool {
        let b = &*rw.body;
        let mut cstrs: Vec<OpId> = Vec::new();
        for v in &b[op].operands() {
            let Some(c) = b.def_of::<shape::CstrBroadcastableOp>(*v) else { return false };
            if !cstrs.contains(&c) {
                cstrs.push(c);
            }
        }
        if cstrs.len() <= 1 {
            return false;
        }
        let mut shapes: Vec<(OpId, Vec<ValueId>)> = cstrs.iter().map(|c| (*c, b[*c].operands().to_vec())).collect();
        shapes.sort_by(|x, y| b[y.0].operands().len().cmp(&b[x.0].operands().len()));
        let mut erased = Vec::new();
        let mut i = 0;
        while i < shapes.len() {
            let cover = shapes[i].1.clone();
            let (keep, drop): (Vec<_>, Vec<_>) = shapes.drain(i + 1..).partition(|(_, s)| !s.iter().all(|v| cover.contains(v)));
            erased.extend(drop.into_iter().map(|(c, _)| c));
            shapes.extend(keep);
            i += 1;
        }
        if erased.is_empty() {
            return false;
        }
        let unique: Vec<ValueId> = shapes.iter().map(|(c, _)| b[*c].results[0]).collect();
        let ty = b[b[op].results[0]].ty.clone();
        { let o_: &[ValueId] = &unique; rw.replace_by(op, shape::AssumingAllOp { inputs: o_[0..].to_vec(), inputs_ty: ty.clone(), result: ty, ..Default::default() }) };
        for c in erased {
            if rw.body[rw.body[c].results[0]].uses.is_empty() {
                rw.erase_op(c);
            }
        }
        true
    }

    #[rewrite(shape::AssumingAllOp)]
    fn assuming_all_to_cstr_eq_canonicalization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::AssumingAllOp<'a>) -> bool {
        let b = &*rw.body;
        let mut shapes: Vec<ValueId> = Vec::new();
        for w in &b[op].operands() {
            let Some(e) = b.def_of::<shape::CstrEqOp>(*w) else { return false };
            let these = &b[e].operands();
            let disjoint = !these.iter().any(|s| shapes.contains(s));
            if !shapes.is_empty() && !these.is_empty() && disjoint {
                return false;
            }
            shapes.extend(these.iter().copied());
        }
        let ty = b[b[op].results[0]].ty.clone();
        { let o_: &[ValueId] = &shapes; rw.replace_by(op, shape::CstrEqOp { shapes: o_[0..].to_vec(), shapes_ty: rw.body.types(&o_[0..]), result: ty, ..Default::default() }) };
        true
    }

    #[rewrite(shape::AssumingAllOp)]
    fn remove_duplicate_assuming_all<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::AssumingAllOp<'a>) -> bool {
        rw.remove_duplicate_operands(op)
    }
