
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(bufferization::DeallocOp)]
    fn dealloc_remove_duplicate_dealloc_memrefs<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let (mut memrefs, mut conditions): (Vec<ValueId>, Vec<ValueId>) = (Vec::new(), Vec::new());
        rw.set_before(op);
        for (m, c) in d.memrefs.iter().zip(&d.conditions) {
            match memrefs.iter().position(|x| x == m) {
                Some(k) if conditions[k] != *c => {
                    let ty = rw.body[*c].ty.clone();
                    let o = rw.emit(arith::OrI { lhs: conditions[k], rhs: *c, result: ty, ..Default::default() });
                    conditions[k] = rw.body[o].results[0];
                }
                Some(_) => {}
                None => {
                    memrefs.push(*m);
                    conditions.push(*c);
                }
            }
        }
        Dealloc::update(rw, op, memrefs, conditions)
    }

    #[rewrite(bufferization::DeallocOp)]
    fn dealloc_remove_duplicate_retained_memrefs<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let mut retained: Vec<ValueId> = Vec::new();
        let mut index = Vec::new();
        for r in &d.retained {
            match retained.iter().position(|x| x == r) {
                Some(k) => index.push(k),
                None => {
                    index.push(retained.len());
                    retained.push(*r);
                }
            }
        }
        if retained.len() == d.retained.len() {
            return false;
        }
        let retained_ty = retained.iter().map(|v| rw.body[*v].ty.clone()).collect();
        let updated_conditions = alloc::vec![Type::int(1); retained.len()];
        let new = bufferization::DeallocOp { retained, retained_ty, updated_conditions, ..d };
        rw.set_before(op);
        let n = rw.emit(new);
        let results: Vec<ValueId> = index.iter().map(|k| rw.body[n].results[*k]).collect();
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(bufferization::DeallocOp)]
    fn erase_empty_dealloc<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        if !d.memrefs.is_empty() {
            return false;
        }
        let n = rw.body[op].results.len();
        rw.set_before(op);
        let f = rw.emit(arith::Constant { value: mlirformat::Attribute::Bool(false), result: Type::int(1), ..Default::default() });
        let v = rw.body[f].results[0];
        rw.replace_op(op, &alloc::vec![v; n]);
        true
    }

    #[rewrite(bufferization::DeallocOp)]
    fn erase_always_false_dealloc<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let (memrefs, conditions): (Vec<ValueId>, Vec<ValueId>) = d.memrefs.iter().zip(&d.conditions).filter(|(_, c)| rw.body.int_constant(**c) != Some(0)).map(|(m, c)| (*m, *c)).unzip();
        Dealloc::update(rw, op, memrefs, conditions)
    }

    #[rewrite(bufferization::DeallocOp)]
    fn skip_extract_metadata_of_alloc<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let b = &*rw.body;
        let memrefs = d
            .memrefs
            .iter()
            .map(|m| match b.def_as::<memref::ExtractStridedMetadataOp>(*m) {
                Some((_, e)) => {
                    let a = e.source;
                    match b[a].def {
                        Def::Result(alloc, _) if b.effect_on(alloc, EffectKind::Allocate, a) => a,
                        _ => *m,
                    }
                }
                None => *m,
            })
            .collect();
        Dealloc::update(rw, op, memrefs, d.conditions)
    }

    #[rewrite(bufferization::DeallocOp)]
    fn remove_alloc_dealloc_pair_when_no_other_users<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, d: bufferization::DeallocOp<'a>) -> bool {
        let b = &*rw.body;
        let (mut memrefs, mut conditions, mut erase) = (Vec::new(), Vec::new(), Vec::new());
        for (m, c) in d.memrefs.iter().zip(&d.conditions) {
            if let Def::Result(alloc, _) = b[*m].def
                && b.effect_on(alloc, EffectKind::Allocate, *m)
                && b.single_effect_on(alloc, EffectKind::Allocate, *m)
                && b[*m].uses.len() == 1
            {
                erase.push(alloc);
                continue;
            }
            memrefs.push(*m);
            conditions.push(*c);
        }
        if !Dealloc::update(rw, op, memrefs, conditions) {
            return false;
        }
        for a in erase {
            rw.erase_op(a);
        }
        true
    }
