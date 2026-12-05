
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::GenerateOp)]
    fn static_tensor_generate<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::GenerateOp<'a>) -> bool {
        let b = &*rw.body;
        let ty = b[b[op].results[0]].ty.clone();
        let (new_ty, kept) = b.static_dims(&ty, &b[op].operands());
        if new_ty == ty {
            return false;
        }
        rw.set_before(op);
        let region = rw.new_region();
        let new = rw.emit_with(alloc::boxed::Box::new(tensor::GenerateOp { dynamic_extents: kept.to_vec(), body: region, dynamic_extents_ty: Type::Index, result: new_ty, ..Default::default() }), |b, g| {
            b.add_region(g);
        });
        let (from, into) = (rw.body[op].regions()[0], rw.body[new].regions()[0]);
        rw.inline_region_before(from, into, None);
        let v = rw.body[new].results[0];
        rw.replace_with_cast(op, v, ty);
        true
    }
