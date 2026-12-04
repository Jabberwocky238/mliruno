
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(gpu::WaitOp)]
    fn erase_redundant_gpu_wait_op_pairs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, w: gpu::WaitOp<'a>) -> bool {
        let b = &*rw.body;
        let lone = |v: &crate::ValueId| b.def_as::<gpu::WaitOp>(*v).is_some_and(|(_, w)| w.async_dependencies.is_empty());
        if !w.async_dependencies.iter().any(lone) {
            return false;
        }
        let kept: alloc::vec::Vec<_> = w.async_dependencies.iter().copied().filter(|v| !lone(v)).collect();
        rw.modify(op, |b| b.set_operands(op, kept.into_iter().collect::<crate::Ids<_>>()));
        true
    }

    #[rewrite(gpu::WaitOp)]
    fn simplify_gpu_wait_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, w: gpu::WaitOp<'a>) -> bool {
        let b = &*rw.body;
        let token = b[op].results.first().copied();
        match (w.async_dependencies.len(), token) {
            (0, None) => rw.erase_op(op),
            (1, Some(_)) => rw.replace_op(op, &w.async_dependencies),
            (_, Some(t)) if b[t].uses.is_empty() => rw.erase_op(op),
            _ => return false,
        }
        true
    }
