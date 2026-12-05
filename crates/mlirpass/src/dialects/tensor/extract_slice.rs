
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::ExtractSliceOp)]
    fn extract_slice_constant_arguments<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExtractSliceOp<'a>) -> bool {
        constant_slice_arguments(rw, op, false)
    }

    #[rewrite(tensor::ExtractSliceOp)]
    fn extract_slice_op_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExtractSliceOp<'a>) -> bool {
        let b = &*rw.body;
        if b[op].operands().iter().any(|v| b.is_const_index(*v)) {
            return false;
        }
        let Some(cast) = b.foldable_cast(b[op].operands()[0]) else { return false };
        let src = b[cast].operands()[0];
        let lists = b.slice_lists(op);
        if !ofr_in_bounds(&b[src].ty.dims().unwrap_or_default(), &lists[0], &lists[1], &lists[2]) {
            return false;
        }
        let ty = b[b[op].results[0]].ty.clone();
        rw.replace_by(op, crate::patterns::slice::extract_slice(&rw.body, src, &lists, ty));
        true
    }
