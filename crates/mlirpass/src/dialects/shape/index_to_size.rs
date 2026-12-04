
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(shape::IndexToSizeOp, benefit = 2)]
    fn size_to_index_to_size<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::IndexToSizeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<shape::SizeToIndexOp>(b[op].operands()[0]) else { return false };
        let v = b[inner].operands()[0];
        rw.replace_op(op, &[v]);
        true
    }
