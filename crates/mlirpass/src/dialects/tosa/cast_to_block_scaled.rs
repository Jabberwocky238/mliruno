
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::CastToBlockScaledOp)]
    fn cancelling_cast_to_from_block_scaled<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::CastToBlockScaledOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(from) = b.def_of::<tosa::CastFromBlockScaledOp>(b[op].operands()[0]) else { return false };
        let (data, scale) = (b[from].operands()[0], b[from].operands()[1]);
        let r = &b[op].results;
        if b[data].ty != b[r[0]].ty || b[scale].ty != b[r[1]].ty || b[from].get("block_size") != b[op].get("block_size") {
            return false;
        }
        rw.replace_op(op, &[data, scale]);
        true
    }
