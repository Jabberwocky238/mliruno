
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::ParallelInsertSliceOp)]
    fn parallel_insert_slice_constant_arguments<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ParallelInsertSliceOp<'a>) -> bool {
        constant_slice_arguments(rw, op, true)
    }

    #[rewrite(tensor::ParallelInsertSliceOp)]
    fn parallel_insert_slice_op_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ParallelInsertSliceOp<'a>) -> bool {
        insert_slice_cast(rw, op)
    }

    #[rewrite(tensor::ParallelInsertSliceOp)]
    fn parallel_insert_slice_op_source_cast_inserter<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ParallelInsertSliceOp<'a>) -> bool {
        insert_slice_source_cast(rw, op)
    }
