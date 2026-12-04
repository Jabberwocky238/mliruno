
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::SelectOp)]
    fn select_of_logical_not<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::SelectOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(not) = b.def_of::<tosa::LogicalNotOp>(b[op].operands()[0]) else { return false };
        let ops = alloc::vec![b[not].operands()[0], b[op].operands()[2], b[op].operands()[1]];
        rw.modify(op, |b| b.set_operands(op, ops));
        true
    }
