
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::AllocOp)]
    fn simplify_alloc_const<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, a: memref::AllocOp<'a>) -> bool { simplify_alloc_const(rw, op, a) }

    #[rewrite(memref::AllocOp)]
    fn simplify_dead_alloc<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::AllocOp<'a>) -> bool { simplify_dead_alloc(rw, op) }
