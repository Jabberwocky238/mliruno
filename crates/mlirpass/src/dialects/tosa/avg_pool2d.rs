
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::AvgPool2dOp)]
    fn avg_pool2d_is_no_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::AvgPool2dOp<'a>) -> bool {
        let b = &*rw.body;
        let input = b[op].operands()[0];
        if b[input].ty != b[b[op].results[0]].ty || !matches!(b[input].ty.element_type(), Type::Float(_)) {
            return false;
        }
        if b.constant_of(b[op].operands()[1]).is_none() || b.constant_of(b[op].operands()[2]).is_none() || !Pool::of(b, op).unit() {
            return false;
        }
        rw.replace_op(op, &[input]);
        true
    }
