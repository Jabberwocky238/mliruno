
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(gpu::MemcpyOp)]
    fn erase_trivial_copy_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, m: gpu::MemcpyOp<'a>) -> bool {
        let b = &*rw.body;
        let (deps, dst) = (m.async_dependencies, m.dst);
        let Some(def) = b.def_op(dst) else { return false };
        let single = |o: OpId, kind: EffectKind| b.effects_of(o).is_some_and(|es| !es.is_empty() && es.iter().all(|e| e.kind == kind && e.value.is_none_or(|v| v == dst)));
        if !single(def, EffectKind::Allocate) || b[dst].uses.iter().any(|u| u.op != op && !single(u.op, EffectKind::Free)) {
            return false;
        }
        let token = !b[op].results.is_empty();
        if deps.len() > 1 || deps.is_empty() == token {
            return false;
        }
        rw.replace_op(op, &deps);
        true
    }
