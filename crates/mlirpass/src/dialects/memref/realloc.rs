
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::ReallocOp)]
    fn simplify_dead_realloc<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ReallocOp<'a>) -> bool { simplify_dead_alloc(rw, op) }
