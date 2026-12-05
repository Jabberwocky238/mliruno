
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(spirv::UModOp)]
    fn u_mod_simplification<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::UModOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(prev) = b.def_op(b[op].operands()[0]).filter(|d| b[*d].is::<spirv::UModOp>()) else { return false };
        let (Some(p), Some(c)) = (constant(b, b[prev].operands()[1]), constant(b, b[op].operands()[1])) else { return false };
        let n = p.values.len().max(c.values.len());
        if !(0..n).all(|i| matches!((p.at(i).int(), c.at(i).int()), (Some(x), Some(y)) if x.urem(y).is_some_and(ApInt::is_zero))) {
            return false;
        }
        let ops = [b[prev].operands()[0], b[op].operands()[1]];
        let ty = b[b[op].results[0]].ty.clone();
        rw.replace_by(op, spirv::UModOp { operand1: ops[0], operand2: ops[1], result: ty, ..Default::default() });
        true
    }
