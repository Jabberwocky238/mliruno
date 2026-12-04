
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::Conv2DOp)]
    fn fold_pad_to_conv2d<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: tosa::Conv2DOp<'a>) -> bool {
        let local_bound = c.local_bound.clone().or(Some(Attribute::Bool(false)));
        Tf::fold_pad(rw, op, c.input, &c.pad, None, &|input, input_ty, pad| alloc::boxed::Box::new(tosa::Conv2DOp { input, input_ty, pad, local_bound: local_bound.clone(), ..c.clone() }))
    }
