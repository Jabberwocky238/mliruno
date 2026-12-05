
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(scf::ParallelOp)]
    fn parallel_op_single_or_zero_iteration_dims_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf::ParallelOp<'a>) -> bool {
        parallel_single_or_zero(rw, op)
    }

    #[rewrite(scf::ParallelOp)]
    fn merge_nested_parallel_loops<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf::ParallelOp<'a>) -> bool {
        merge_nested_parallel(rw, op)
    }
