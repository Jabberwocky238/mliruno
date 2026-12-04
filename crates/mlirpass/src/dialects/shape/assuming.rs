
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(shape::AssumingOp)]
    fn assuming_op_remove_unused_results<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::AssumingOp<'a>) -> bool {
        let b = &*rw.body;
        let region = b[op].regions()[0];
        let body = b[region].blocks[0];
        let yield_op = b.last_op(body).expect("terminated");
        let results = b[op].results.clone();
        let kept: Vec<ValueId> = results.iter().zip(&b[yield_op].operands()).filter(|(r, _)| !b[**r].uses.is_empty()).map(|(_, y)| *y).collect();
        if kept.len() == b[yield_op].operands().len() {
            return false;
        }
        let witness = b[op].operands()[0];
        rw.set_end(body);
        { let o_: &[ValueId] = &kept; rw.replace_by(yield_op, shape::AssumingYieldOp { operands: o_[0..].to_vec(), operands_ty: rw.body.types(&o_[0..]), ..Default::default() }) };
        rw.set_before(op);
        let types = rw.body.types(&kept);
        let new = { let __region_do_region = rw.new_region(); rw.emit_with(alloc::boxed::Box::new(shape::AssumingOp::new(witness, __region_do_region, rw.body[witness].ty.clone(), (types).to_vec())), |b, o| {
            b.add_region(o);
        }) };
        let into = rw.body[new].regions()[0];
        rw.inline_region_before(region, into, None);
        let mut src = rw.body[new].results.clone().into_iter();
        for r in results {
            if !rw.body[r].uses.is_empty() {
                let to = src.next().expect("one per used result");
                rw.replace_all_uses(r, to);
            }
        }
        rw.erase_op(op);
        true
    }

    #[rewrite(shape::AssumingOp)]
    fn assuming_with_true<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::AssumingOp<'a>) -> bool {
        let b = &*rw.body;
        if b.def_of::<shape::ConstWitnessOp>(b[op].operands()[0]).is_none() {
            return false;
        }
        rw.inline_assuming(op);
        true
    }
