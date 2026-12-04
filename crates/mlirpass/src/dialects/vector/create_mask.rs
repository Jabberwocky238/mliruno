
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::CreateMaskOp)]
    fn create_mask_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::CreateMaskOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b.result_ty(op);
        let (mut shape, mut scal) = vshape(&rt).unwrap_or_default();
        if shape.is_empty() {
            shape = vec![1];
            scal = vec![false];
        }
        let mut dims = Vec::new();
        for (i, v) in b[op].operands().iter().enumerate() {
            if let Some(c) = b.const_index(*v) {
                if scal[i] && c >= 0 {
                    return false;
                }
                dims.push(c);
            } else if let Some(m) = vscale_multiplier(b, *v) {
                if m < shape[i] {
                    return false;
                }
                dims.push(m);
            } else {
                return false;
            }
        }
        for (d, s) in dims.iter_mut().zip(&shape) {
            *d = (*d).clamp(0, *s);
        }
        if dims.contains(&0) {
            dims = vec![0; dims.len()];
        }
        rw.replace_by(op, vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&dims), result: rt, ..Default::default() });
        true
    }
