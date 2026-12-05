
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(scf_hand::ExecuteRegion)]
    fn multi_block_execute_inliner<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::ExecuteRegion<'a>) -> bool {
        let b = &*rw.body;
        if b[op].get("no_inline").is_some() {
            return false;
        }
        let Some(parent) = b.parent_op(op) else { return false };
        if !(b.has(parent, mlirformat::Trait::FunctionOpInterface) || b[parent].is::<scf_hand::ExecuteRegion>()) {
            return false;
        }
        let prev = b[op].parent.expect("placed");
        let region = b[op].regions()[0];
        let entry = b[region].blocks[0];
        let post = rw.split_block(prev, op);
        rw.set_end(prev);
        rw.emit(cf::Br { dest: entry, ..Default::default() });
        for blk in rw.body[region].blocks.clone() {
            let Some(t) = rw.body.last_op(blk) else { continue };
            if rw.body[t].is::<scf::YieldOp>() {
                rw.set_before(t);
                let vals = rw.body[t].operands();
                let tys = rw.body.types(&vals);
                rw.emit(cf::Br { dest: post, dest_operands: vals.to_vec(), dest_types: tys, ..Default::default() });
                rw.erase_op(t);
            }
        }
        let outer = rw.body[prev].parent.expect("in region");
        rw.inline_region_before(region, outer, Some(post));
        let args: Vec<ValueId> = rw.body[op].results.clone().into_iter().map(|r| {
            let ty = rw.body[r].ty.clone();
            rw.body.add_arg(post, ty)
        }).collect();
        rw.replace_op(op, &args);
        true
    }
