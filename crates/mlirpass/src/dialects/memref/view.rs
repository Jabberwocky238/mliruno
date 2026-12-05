
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::ViewOp)]
    fn view_op_shape_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ViewOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b[b[op].results[0]].ty.clone();
        let Type::Shaped(s) = &rt else { return false };
        let sizes = &b[op].operands()[2..];
        let mut next = sizes.iter();
        let mut dynamic = Vec::new();
        let Some(shape) = s.shape.as_ref().map(|dims| dims.iter().map(|d| match d {
            Dim::Dynamic => {
                let v = *next.next().expect("a size per dynamic dim");
                match b.ofr_int(Ofr::V(v)).filter(|c| *c >= 0) {
                    Some(c) => Dim::Static(c),
                    None => {
                        dynamic.push(v);
                        Dim::Dynamic
                    }
                }
            }
            d => d.clone(),
        }).collect::<Vec<_>>()) else { return false };
        if dynamic.len() == sizes.len() {
            return false;
        }
        let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { shape: Some(shape), ..*s.clone() }));
        let mut ops = b[op].operands()[..2].to_vec();
        ops.extend(dynamic);
        rw.set_before(op);
        let new = { let o_: &[ValueId] = &ops; rw.emit(memref::ViewOp { source: o_[0], byte_shift: o_[1], sizes: o_[2..].to_vec(), source_ty: rw.body[o_[0]].ty.clone(), byte_shift_ty: Type::Index, sizes_ty: Type::Index, result: ty, ..Default::default() }) };
        let new = rw.body[new].results[0];
        rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        true
    }

    #[rewrite(memref::ViewOp)]
    fn view_op_memref_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ViewOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(c) = b.def_of::<memref::CastOp>(b[op].operands()[0]) else { return false };
        let mut ops = b[op].operands();
        ops[0] = b[c].operands()[0];
        let rt = b[b[op].results[0]].ty.clone();
        { let o_: &[ValueId] = &ops; rw.replace_by(op, memref::ViewOp { source: o_[0], byte_shift: o_[1], sizes: o_[2..].to_vec(), source_ty: rw.body[o_[0]].ty.clone(), byte_shift_ty: Type::Index, sizes_ty: Type::Index, result: rt, ..Default::default() }) };
        true
    }
