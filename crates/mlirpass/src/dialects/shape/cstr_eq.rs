
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(shape::CstrEqOp)]
    fn cstr_eq_eq_ops<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::CstrEqOp<'a>) -> bool {
        let b = &*rw.body;
        if !b[op].operands().windows(2).all(|w| w[0] == w[1]) {
            return false;
        }
        let ty = b[b[op].results[0]].ty.clone();
        rw.replace_by(op, shape::ConstWitnessOp { passing: Attribute::Bool(true), result: ty, ..Default::default() });
        true
    }
