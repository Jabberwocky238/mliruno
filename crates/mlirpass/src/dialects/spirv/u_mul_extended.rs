
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(spirv::UMulExtendedOp)]
    fn u_mul_extended_fold<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::UMulExtendedOp<'a>) -> bool {
        mul_extended(rw, op, false)
    }

    #[rewrite(spirv::UMulExtendedOp)]
    fn u_mul_extended_op_x_one<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::UMulExtendedOp<'a>) -> bool {
        let (lhs, rhs) = (rw.body[op].operands()[0], rw.body[op].operands()[1]);
        if !is_int(rw.body, rhs, 1) {
            return false;
        }
        rw.set_before(op);
        let ct = rw.body[lhs].ty.clone();
        let zero = match &ct {
            Type::Shaped(s) => Const::splat(Scalar::Int(ApInt::zero(s.elem.bit_width().unwrap_or(32))), ct.clone()).into(),
            t => Attribute::integer(0, t.clone()),
        };
        let z = rw.emit(spirv::ConstantOp::new(zero, ct.clone()));
        let z = rw.body[z].results[0];
        construct(rw, op, &[lhs, z]);
        true
    }
