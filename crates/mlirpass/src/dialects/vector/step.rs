
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::StepOp)]
    fn step_compare_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::StepOp<'a>) -> bool {
        let b = &*rw.body;
        let r = b[op].results[0];
        let n: i64 = vshape(&b[r].ty).map_or(1, |s| s.0.iter().product());
        for u in b[r].uses.iter().rev() {
            if !b[u.op].is::<arith::CmpI>() || u.index != 0 {
                continue;
            }
            let Some(c) = b.const_index(b[u.op].operands()[1]) else { continue };
            let Some(pred) = b[u.op].get("predicate").and_then(|a| if let Attribute::Int { lit, .. } = a { lit.parse::<i64>().ok() } else { None }) else { continue };
            let splat = match pred {
                6 | 9 if n <= c => Some(pred == 6),
                7 | 8 if n - 1 <= c => Some(pred == 7),
                0 | 1 if n <= c => Some(pred == 1),
                _ => None,
            };
            let Some(v) = splat else { continue };
            let cmp = u.op;
            let ty = b[b[cmp].results[0]].ty.clone();
            if vrank(&ty).is_none() {
                continue;
            }
            rw.set_after(cmp);
            let c: Attribute = Const::splat(Scalar::Int(ApInt::new(1, i128::from(v))), ty.clone()).into();
            let o = rw.emit(arith::Constant { value: c, result: ty, ..Default::default() });
            let nv = rw.body[o].results[0];
            rw.replace_op(cmp, &[nv]);
            return true;
        }
        false
    }
