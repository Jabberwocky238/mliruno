
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(cf::Br)]
    fn branch_canonicalize<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::Br<'a>) -> bool {
        let b = &*rw.body;
        let succ = b[op].successors()[0];
        let parent = b[op].parent.expect("placed");
        if succ != parent && b.predecessors(succ).len() == 1 {
            let operands = b[op].operands();
            rw.erase_op(op);
            rw.merge_blocks(succ, parent, &operands);
            return true;
        }
        let operands = b[op].operands();
        if succ == parent {
            return false;
        }
        if let Some((dest, fwd)) = b.collapse_branch(succ, &operands) {
            return rw.br(op, dest, &fwd);
        }
        CfCanon::uniform_block_args(rw, succ)
    }
