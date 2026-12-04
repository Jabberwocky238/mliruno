
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::AvgPool2dAdaptiveOp)]
    fn avg_pool2d_adaptive_to_avg_pool2d<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, a: tosa::AvgPool2dAdaptiveOp<'a>) -> bool {
        let Some([kernel, stride, pad]) = Pool::from_adaptive(rw.body, [a.kernel, a.stride, a.pad]) else { return false };
        rw.replace_by(op, tosa::AvgPool2dOp { input: a.input, input_zp: a.input_zp, output_zp: a.output_zp, kernel, stride, pad, acc_type: a.acc_type, input_ty: a.input_ty, input_zp_ty: a.input_zp_ty, output_zp_ty: a.output_zp_ty, output: a.output, ..Default::default() });
        true
    }
