
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::AllocaScopeOp)]
    fn alloca_scope_inliner<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::AllocaScopeOp<'a>) -> bool {
        let b = &*rw.body;
        let children = |o: OpId| -> Vec<OpId> { b[o].regions().iter().flat_map(|r| &b[*r].blocks).flat_map(|k| b.ops(*k)).collect() };
        let mut work: Vec<OpId> = children(op);
        let mut potential = false;
        while let Some(o) = work.pop() {
            let itself = !b.has(o, mlirformat::Trait::HasRecursiveMemoryEffects) && (!b.has(o, mlirformat::Trait::MemoryEffectOpInterface) || b[o].is::<memref::AllocaOp>());
            if itself {
                potential = true;
                break;
            }
            if !b.has(o, mlirformat::Trait::AutomaticAllocationScope) {
                work.extend(children(o));
            }
        }
        if potential {
            let Some(parent) = b.parent_op(op) else { return false };
            let block = b[op].parent.expect("placed");
            let ops = &b.block_ops(block);
            let last = ops.len() >= 2 && ops[ops.len() - 2] == op;
            if !b.has(parent, mlirformat::Trait::AutomaticAllocationScope) || !last {
                return false;
            }
        }
        let block = b[b[op].regions()[0]].blocks[0];
        let term = b.last_op(block).expect("terminator");
        let results = b[term].operands();
        let parent = b[op].parent.expect("placed");
        rw.inline_block_before(block, parent, Some(op), &[]);
        rw.replace_op(op, &results);
        rw.erase_op(term);
        true
    }

    #[rewrite(memref::AllocaScopeOp)]
    fn alloca_scope_hoister<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::AllocaScopeOp<'a>) -> bool {
        let b = &*rw.body;
        let auto = |o: OpId| b.has(o, mlirformat::Trait::AutomaticAllocationScope);
        let last = |o: OpId| {
            let Some(block) = b[o].parent else { return false };
            let ops = b.block_ops(block);
            let one = b[block].parent.is_some_and(|r| b[r].blocks.len() == 1);
            one && ops.len() >= 2 && ops[ops.len() - 2] == o && ops.last().is_some_and(|t| b.might_have(*t, mlirformat::Trait::IsTerminator))
        };
        let mut up = op;
        let has_scope = loop {
            match b.parent_op(up) {
                Some(p) if auto(p) => break true,
                Some(p) => up = p,
                None => break false,
            }
        };
        let Some(mut outer) = b.parent_op(op) else { return false };
        if !has_scope || auto(outer) || !last(op) || !last(outer) {
            return false;
        }
        loop {
            let Some(p) = b.parent_op(outer) else { return false };
            if auto(p) {
                break;
            }
            outer = p;
            if !last(outer) {
                return false;
            }
        }
        let inside = |v: ValueId| {
            let mut r = b.value_block(v).and_then(|k| b[k].parent);
            while let Some(region) = r {
                if b[region].parent == outer {
                    return true;
                }
                r = b[b[region].parent].parent.and_then(|k| b[k].parent);
            }
            false
        };
        let hoist: Vec<OpId> = b.ops_in(op).into_iter().filter(|a| b[*a].is::<memref::AllocaOp>() && !b[*a].operands().iter().any(|v| inside(*v))).collect();
        if hoist.is_empty() {
            return false;
        }
        rw.set_before(outer);
        for a in hoist {
            let mut map = crate::Mapping::default();
            let c = rw.clone(a, &mut map);
            let rs = rw.body[c].results.clone();
            rw.replace_op(a, &rs);
        }
        true
    }
