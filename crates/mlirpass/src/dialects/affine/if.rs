
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(affine_ops::If)]
    fn simplify_dead_else<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::If<'a>) -> bool {
        let b = &*rw.body;
        let er = b[op].regions()[1];
        let Some(&blk) = b[er].blocks.first() else { return false };
        if b.len_ops(blk) != 1 || !b[op].results.is_empty() {
            return false;
        }
        rw.erase_block(blk);
        rw.touched(op);
        true
    }

    #[rewrite(affine_ops::If)]
    fn always_true_or_false_if<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: affine_ops::If<'a>) -> bool {
        let b = &*rw.body;
        let Some(set) = b.integer_set(op, "condition") else { return false };
        let empty = set.constraints == [(AffineExpr::Const(1), true)];
        let always = set.constraints == [(AffineExpr::Const(0), true)];
        let has_else = b[b[op].regions()[1]].blocks.first().is_some();
        let block = if empty {
            if b[op].results.is_empty() && !has_else {
                rw.erase_op(op);
                return true;
            }
            b[b[op].regions()[1]].blocks[0]
        } else if always {
            b[b[op].regions()[0]].blocks[0]
        } else {
            return false;
        };
        let term = b.last_op(block).expect("terminator");
        let vals = b[term].operands();
        rw.inline_block_before(block, b[op].parent.expect("placed"), Some(op), &[]);
        rw.replace_op(op, &vals);
        rw.erase_op(term);
        true
    }
