
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::MaxPool2dAdaptiveOp)]
    fn max_pool2d_adaptive_to_max_pool2d<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, m: tosa::MaxPool2dAdaptiveOp<'a>) -> bool {
        let Some([kernel, stride, pad]) = Pool::from_adaptive(rw.body, [m.kernel, m.stride, m.pad]) else { return false };
        rw.replace_by(op, tosa::MaxPool2dOp { input: m.input, kernel, stride, pad, nan_mode: m.nan_mode, input_ty: m.input_ty, output: m.output, ..Default::default() });
        true
    }
