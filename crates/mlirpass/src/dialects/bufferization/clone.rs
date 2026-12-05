
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(bufferization::CloneOp)]
    fn simplify_clones<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, clone: bufferization::CloneOp<'a>) -> bool {
        let b = &*rw.body;
        let out = b[op].results[0];
        if b[out].uses.is_empty() {
            rw.erase_op(op);
            return true;
        }
        let source = clone.input;
        let (sty, cty) = (clone.input_ty.clone(), clone.output.clone());
        if sty != cty && !crate::memref_cast_compatible(&sty, &cty) {
            return false;
        }
        let mut canonical = source;
        while let Def::Result(d, 0) = b[canonical].def
            && let Some(view) = b.iface::<dyn ViewLikeOpInterface<'static, crate::BodyCx>>(d)
        {
            canonical = view.get_view_source(b, d);
        }
        let (Some(clone_dealloc), Some(source_dealloc)) = (b.find_dealloc(out), b.find_dealloc(canonical)) else { return false };
        if let (Some(c), Some(s)) = (clone_dealloc, source_dealloc)
            && b[c].parent == b[s].parent
        {
            return false;
        }
        let block = b[op].parent;
        let Some(redundant) = clone_dealloc.filter(|c| b[*c].parent == block).or(source_dealloc.filter(|s| b[*s].parent == block)) else { return false };
        let ops = &b.block_ops(block.expect("placed"));
        let Some(at) = ops.iter().position(|o| *o == op) else { return false };
        let Some(end) = ops.iter().position(|o| *o == redundant).filter(|e| *e > at) else { return false };
        if ops[at + 1..end].iter().any(|o| b.has_effect(*o, EffectKind::Free)) {
            return false;
        }
        rw.set_before(op);
        let v = if sty == cty {
            source
        } else {
            let c = rw.emit(memref::CastOp { source, source_ty: sty, dest: cty, ..Default::default() });
            rw.body[c].results[0]
        };
        rw.replace_op(op, &[v]);
        rw.erase_op(redundant);
        true
    }
