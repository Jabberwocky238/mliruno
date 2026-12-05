
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(spirv::AccessChainOp)]
    fn combine_chained_access_chain<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::AccessChainOp<'a>) -> bool {
        let Some(parent) = rw.body.def_op(rw.body[op].operands()[0]).filter(|d| rw.body[*d].is::<spirv::AccessChainOp>()) else { return false };
        let mut ops = rw.body[parent].operands();
        ops.extend_from_slice(&rw.body[op].operands()[1..]);
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        { let o_: &[ValueId] = &ops; rw.replace_by(op, spirv::AccessChainOp { base_ptr: o_[0], indices: o_[1..].to_vec(), base_ptr_ty: rw.body[o_[0]].ty.clone(), indices_ty: rw.body.types(&o_[1..]), component_ptr: ty, ..Default::default() }) };
        true
    }
