
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::ClampOp)]
    fn clamp_is_no_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::ClampOp<'a>) -> bool {
        let b = &*rw.body;
        let input = b[op].operands()[0];
        let elem = b[input].ty.element_type().clone();
        let (Some(lo), Some(hi)) = (scalar_attr(b[op].get("min_val").as_ref()), scalar_attr(b[op].get("max_val").as_ref())) else { return false };
        let noop = match (&elem, lo, hi) {
            (Type::Float(_), Scalar::Float(l), Scalar::Float(h)) => l.is_inf() && l.is_negative() && h.is_inf() && !h.is_negative(),
            (Type::Integer { width, signedness }, Scalar::Int(l), Scalar::Int(h)) if *signedness == Signedness::Unsigned || *width == 1 => {
                l.unsigned() == 0 && h.unsigned() >= ApInt::all_ones(*width).unsigned()
            }
            (Type::Integer { width, .. }, Scalar::Int(l), Scalar::Int(h)) => l.signed() <= ApInt::signed_min(*width).signed() && h.signed() >= ApInt::signed_max(*width).signed(),
            _ => false,
        };
        if !noop {
            return false;
        }
        rw.replace_op(op, &[input]);
        true
    }

    #[rewrite(tosa::ClampOp)]
    fn clamp_clamp_optimization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: tosa::ClampOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<tosa::ClampOp>(b[op].operands()[0]) else { return false };
        let mode = |o: OpId| match b[o].get("nan_mode") {
            Some(Attribute::Extended { ext, .. }) => ext.body.as_deref().unwrap_or("<PROPAGATE>").contains("IGNORE"),
            _ => false,
        };
        let (outer_ignore, inner_ignore) = (mode(op), mode(inner));
        if outer_ignore && !inner_ignore {
            return false;
        }
        let get = |o: OpId, n: &str| scalar_attr(b[o].get(n).as_ref());
        let (Some(l1), Some(h1), Some(l2), Some(h2)) = (get(op, "min_val"), get(op, "max_val"), get(inner, "min_val"), get(inner, "max_val")) else { return false };
        let src = b[inner].operands()[0];
        let elem = Tf::storage(b[src].ty.element_type());
        let (lo, hi) = match (l1, h1, l2, h2) {
            (Scalar::Float(a), Scalar::Float(b_), Scalar::Float(c), Scalar::Float(d)) => {
                let lt = |x: ApFloat, y: ApFloat| x.compare(y) == Some(core::cmp::Ordering::Less);
                if !(lt(a, d) && lt(c, b_)) {
                    return false;
                }
                (Scalar::Float(if lt(a, c) { c } else { a }), Scalar::Float(if lt(b_, d) { b_ } else { d }))
            }
            (Scalar::Int(a), Scalar::Int(b_), Scalar::Int(c), Scalar::Int(d)) => {
                let unsigned = matches!(elem, Type::Integer { signedness: Signedness::Unsigned, .. });
                let key = |x: ApInt| if unsigned { x.unsigned() as i128 } else { x.signed() };
                if !(key(a) < key(d) && key(c) < key(b_)) {
                    return false;
                }
                (Scalar::Int(if key(a) < key(c) { c } else { a }), Scalar::Int(if key(b_) < key(d) { b_ } else { d }))
            }
            _ => return false,
        };
        let ignore = outer_ignore != inner_ignore || outer_ignore;
        let input_ty = b[src].ty.clone();
        let nan_mode = Some(Attribute::dialect("tosa.nan_mode", if ignore { "<IGNORE>" } else { "<PROPAGATE>" }));
        rw.replace_by(op, tosa::ClampOp { input: src, input_ty, min_val: Const::scalar(lo, elem.clone()).into(), max_val: Const::scalar(hi, elem).into(), nan_mode, ..c });
        true
    }
