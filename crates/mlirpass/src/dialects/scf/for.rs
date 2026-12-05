
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(scf_hand::For)]
    fn for_op_tensor_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: scf_hand::For<'a>) -> bool {
        const CONTROL: usize = 3;
        let b = &*rw.body;
        let inits_operands = b[op].operands();
        let inits = inits_operands.get(CONTROL..).unwrap_or_default();
        let found = b[op].results.iter().zip(inits).enumerate().find_map(|(k, (r, init))| {
            let cast = b.def_of::<tensor::CastOp>(*init)?;
            let (src, dst) = (b[cast].operands()[0], b[cast].results[0]);
            (b[src].ty != b[dst].ty && Body::preserves_static(&b[dst].ty, &b[src].ty) && b[*r].uses.len() == 1).then_some((k, src))
        });
        let Some((k, src)) = found else { return false };
        let (old_ty, new_ty) = (b[b[op].operands()[CONTROL + k]].ty.clone(), b[src].ty.clone());
        let loc = b[op].loc();
        let block = b.entry(op, 0).expect("a body");
        let cast = |rw: &mut Rewriter<'_, 'a>, v: ValueId, ty: Type<'a>| {
            let vt = rw.body[v].ty.clone();
            let c = rw.emit(tensor::CastOp { source: v, source_ty: vt, dest: ty, ..Default::default() });
            rw.body[c].set_loc(loc.clone());
            c
        };
        let arg = b[block].args[1 + k];
        let result = b[op].results[k];

        rw.modify(op, |body| {
            body.set_operand(op, CONTROL + k, src);
            body[arg].ty = new_ty.clone();
            body[result].ty = new_ty.clone();
        });
        rw.set_start(block);
        let into = cast(rw, arg, old_ty.clone());
        let into = rw.body[into].results[0];
        rw.replace_uses_if(arg, into, |b, u| b[u.op].results.first() != Some(&into));
        let y = rw.body.last_op(block).expect("a terminator");
        rw.set_before(y);
        let yielded = rw.body[y].operands()[k];
        let out = cast(rw, yielded, new_ty.clone());
        let out = rw.body[out].results[0];
        rw.modify(y, |body| body.set_operand(y, k, out));
        rw.set_after(op);
        let after = cast(rw, result, old_ty);
        let after = rw.body[after].results[0];
        rw.replace_uses_if(result, after, |b, u| b[u.op].results.first() != Some(&after));
        true
    }
