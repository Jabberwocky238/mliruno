
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(shape::ShapeOfOp)]
    fn shape_of_from_reshape<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::ShapeOfOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(r) = b.def_of::<tensor::ReshapeOp>(b[op].operands()[0]) else { return false };
        let ty = b[b[op].results[0]].ty.clone();
        if !matches!(&ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor) {
            return false;
        }
        let mut shape = b[r].operands()[1];
        let st = b[shape].ty.clone();
        if st != ty {
            rw.set_before(op);
            if st.element_type() == ty.element_type() {
                shape = rw.put(tensor::CastOp { source: shape, source_ty: st, dest: ty, ..Default::default() });
            } else if !Shp::extent_tensor(&st) {
                shape = rw.put(arith::IndexCast { input: shape, in_ty: st, out: ty, ..Default::default() });
            }
        }
        rw.replace_op(op, &[shape]);
        true
    }

    #[rewrite(shape::ShapeOfOp)]
    fn shape_of_op_to_const_shape<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::ShapeOfOp<'a>) -> bool {
        let b = &*rw.body;
        let arg = &b[b[op].operands()[0]].ty;
        let Some(d) = arg.dims().filter(|d| !d.contains(&Dim::DYNAMIC)) else { return false };
        let ty = b[b[op].results[0]].ty.clone();
        rw.set_before(op);
        let ct = if Shp::is(&ty, "shape") { ty.clone() } else { Type::tensor(&[d.len() as i64], Type::Index) };
        let mut c = rw.put(shape::ConstShapeOp { shape: Shp::index_tensor(&d), result: ct.clone(), ..Default::default() });
        if ct != ty {
            c = rw.put(tensor::CastOp { source: c, source_ty: ct, dest: ty, ..Default::default() });
        }
        rw.replace_op(op, &[c]);
        true
    }
