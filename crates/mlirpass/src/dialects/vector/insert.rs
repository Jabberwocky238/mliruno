
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::InsertOp)]
    fn insert_to_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertOp<'a>) -> bool {
        let b = &*rw.body;
        let vt = b.operand_ty(op, 0);
        let Some((vs, _)) = vshape(&vt) else { return false };
        let dt = b.operand_ty(op, 1);
        let dn: i64 = vshape(&dt).map_or(1, |s| s.0.iter().product());
        if dn != vs.iter().product::<i64>() {
            return false;
        }
        let v = b[op].operands()[0];
        rw.replace_broadcast(op, v, dt)
    }

    #[rewrite(vector::InsertOp)]
    fn insert_splat_to_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = splat_source(b, b[op].operands()[0]) else { return false };
        if splat_source(b, b[op].operands()[1]) != Some(s) {
            return false;
        }
        let rt = b.result_ty(op);
        rw.replace_broadcast(op, s, rt)
    }

    #[rewrite(vector::InsertOp)]
    fn insert_chain_fully_initialized<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::InsertOp<'a>) -> bool {
        let b = &*rw.body;
        let dt = b.operand_ty(op, 1);
        let Some((ds, dsc)) = vshape(&dt) else { return false };
        if dsc.contains(&true) {
            return false;
        }
        let r = b[op].results[0];
        if b[r].uses.iter().any(|u| b[u.op].is::<vector::InsertOp>() && u.index == 1) {
            return false;
        }
        let mut chain = Vec::new();
        let mut current = Some(op);
        while let Some(c) = current {
            if b.has_dynamic_position(c) {
                return false;
            }
            chain.push(c);
            current = b.def_of::<vector::InsertOp>(b[c].operands()[1]);
            if let Some(n) = current && b[b[n].results[0]].uses.len() != 1 {
                return false;
            }
        }
        let size: i64 = ds.iter().product();
        let st = strides(&ds);
        let mut init = vec![false; size as usize];
        let mut count = 0;
        let mut pending = Vec::new();
        for c in chain {
            let pos = b.static_position(c);
            if pos.contains(&POISON) {
                return false;
            }
            let mut full = vec![0; ds.len()];
            full[..pos.len()].copy_from_slice(&pos);
            let begin = linearize(&full, &st);
            let v = b[c].operands()[0];
            let n: i64 = vshape(&b[v].ty).map_or(1, |s| s.0.iter().product());
            for i in begin..begin + n {
                if !init[i as usize] {
                    init[i as usize] = true;
                    count += 1;
                }
            }
            pending.push((begin, n, v));
            if count == size {
                break;
            }
        }
        if count != size {
            return false;
        }
        let mut elements = vec![None; size as usize];
        rw.set_before(op);
        for (begin, n, v) in pending.into_iter().rev() {
            let vt = rw.body[v].ty.clone();
            if vrank(&vt).is_none() {
                elements[begin as usize] = Some(v);
                continue;
            }
            let o = rw.emit(vector::ToElementsOp { source: v, source_ty: rw.body[v].ty.clone(), elements: (vec![elem(&vt).clone(); n as usize]).to_vec(), ..Default::default() });
            for (i, e) in rw.body[o].results.clone().into_iter().enumerate() {
                elements[begin as usize + i] = Some(e);
            }
        }
        let elements: Vec<ValueId> = elements.into_iter().map(|e| e.expect("fully initialized")).collect();
        { let o_: &[ValueId] = &elements; rw.replace_by(op, vector::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: rw.body.types(&o_[0..]), dest: dt, ..Default::default() }) };
        true
    }
