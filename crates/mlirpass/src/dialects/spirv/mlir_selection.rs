
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(spirv::SelectionOp)]
    fn convert_selection_op_to_select<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::SelectionOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(&region) = b[op].regions().first() else { return false };
        let blocks = &b[region].blocks;
        if blocks.len() != 4 {
            return false;
        }
        let (header, merge) = (blocks[0], blocks[3]);
        let [br] = b.block_ops(header)[..] else { return false };
        if !b[br].is::<spirv::BranchConditionalOp>() {
            return false;
        }
        let [tb, fb] = b[br].successors()[..] else { return false };
        let arm = |blk: crate::BlockId| {
            let [store, jump] = b.block_ops(blk)[..] else { return None };
            (b[store].is::<spirv::StoreOp>() && b[jump].is::<spirv::BranchOp>() && b[jump].successors().first() == Some(&merge)).then_some(store)
        };
        let (Some(ts), Some(fs)) = (arm(tb), arm(fb)) else { return false };
        let (ptr, tv, fv) = (b[ts].operands()[0], b[ts].operands()[1], b[fs].operands()[1]);
        let ty = b[tv].ty.clone();
        let scalar_or_vector = matches!(&ty, Type::Integer { .. } | Type::Float(_)) || matches!(&ty, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Vector);
        if ptr != b[fs].operands()[0] || b[ts].all_attrs() != b[fs].all_attrs() || !scalar_or_vector {
            return false;
        }
        let Some(store) = b[ts].typed::<spirv::StoreOp>().cloned() else { return false };
        let cond = b[br].operands()[0];
        rw.set_before(op);
        let sel = rw.emit(spirv::SelectOp { condition: cond, true_value: tv, false_value: fv, condition_ty: rw.body[cond].ty.clone(), result: ty.clone(), ..Default::default() });
        let sel = rw.body[sel].results[0];
        rw.emit(spirv::StoreOp { value: sel, value_ty: ty, ..store });
        rw.erase_op(op);
        true
    }
