
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::AllocaOp)]
    fn simplify_alloca_const<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, a: memref::AllocaOp<'a>) -> bool { simplify_alloc_const(rw, op, a) }

    #[rewrite(memref::AllocaOp)]
    fn simplify_dead_alloca<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::AllocaOp<'a>) -> bool { simplify_dead_alloc(rw, op) }
