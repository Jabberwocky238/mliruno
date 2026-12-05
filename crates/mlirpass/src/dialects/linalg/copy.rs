
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(linalg_hand::Copy)]
    fn erase_self_copy<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: linalg_hand::Copy<'a>) -> bool {
        let b = &*rw.body;
        if c.inputs != c.outputs {
            return false;
        }
        if b.pure_buffer(op) {
            rw.erase_op(op);
        } else {
            rw.replace_op(op, &c.inputs);
        }
        true
    }

    #[rewrite(linalg_hand::Copy)]
    fn fold_fill_with_copy<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg_hand::Copy<'a>) -> bool {
        let b = &*rw.body;
        let (input, output) = (b[op].operands()[0], b[op].operands()[1]);
        let (from, into) = (b.def_of::<linalg_hand::Fill>(input).map(|f| b[f].operands()[0]), b.def_of::<linalg_hand::Fill>(output).map(|f| b[f].operands()[1]));
        rw.set_before(op);
        let r = match (from, into) {
            (Some(value), _) => rw.fill(value, output),
            (None, Some(init)) => rw.copy(input, init),
            _ => return false,
        };
        rw.replace_op(op, &r);
        true
    }
