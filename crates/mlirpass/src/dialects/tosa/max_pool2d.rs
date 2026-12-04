
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::MaxPool2dOp)]
    fn max_pool2d_is_no_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::MaxPool2dOp<'a>) -> bool {
        let b = &*rw.body;
        let input = b[op].operands()[0];
        let propagate = !matches!(b[op].get("nan_mode"), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|m| m.contains("IGNORE")));
        if b[input].ty == b[b[op].results[0]].ty && Pool::of(b, op).unit() && propagate {
            rw.replace_op(op, &[input]);
            return true;
        }
        let (Some(i), Some(o)) = (dims_of(b, input), dims_of(b, b[op].results[0])) else { return false };
        let unit = |d: &[Option<i64>]| d.iter().all(Option::is_some) && d.get(1) == Some(&Some(1)) && d.get(2) == Some(&Some(1));
        if !unit(&i) || !unit(&o) {
            return false;
        }
        rw.replace_op(op, &[input]);
        true
    }

    #[rewrite(tosa::MaxPool2dOp)]
    fn fold_pad_to_max_pool2d<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, m: tosa::MaxPool2dOp<'a>) -> bool {
        Tf::fold_pad(rw, op, m.input, &m.pad, Some(&m.kernel), &|input, input_ty, pad| alloc::boxed::Box::new(tosa::MaxPool2dOp { input, input_ty, pad, ..m.clone() }))
    }
