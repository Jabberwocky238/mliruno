
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::ToElementsOp)]
    fn to_elements_of_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ToElementsOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(bc) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let src = b[bc].operands()[0];
        let Some((ss, _)) = vshape(&b[src].ty) else { return false };
        let Some((ds, _)) = vshape(&b.operand_ty(op, 0)) else { return false };
        let et = elem(&b[src].ty).clone();
        let n: i64 = ss.iter().product();
        rw.set_before(op);
        let o = rw.emit(vector::ToElementsOp { source: src, source_ty: rw.body[src].ty.clone(), elements: (vec![et; n as usize]).to_vec(), ..Default::default() });
        let elems = rw.body[o].results.clone();
        let (dst_st, src_st) = (strides(&ds), strides(&ss));
        let count: i64 = ds.iter().product();
        let mut repl = Vec::new();
        for lin in 0..count {
            let mut rest = lin;
            let idx: Vec<i64> = dst_st.iter().map(|s| { let q = rest / s; rest %= s; q }).collect();
            let si: Vec<i64> = (0..ss.len()).map(|k| if ss[k] == 1 { 0 } else { idx[ds.len() - ss.len() + k] }).collect();
            repl.push(elems[linearize(&si, &src_st) as usize]);
        }
        rw.replace_op(op, &repl);
        true
    }
