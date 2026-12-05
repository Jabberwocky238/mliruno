
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(bufferization::AllocTensorOp)]
    fn replace_static_shape_dims<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, a: bufferization::AllocTensorOp<'a>) -> bool {
        let b = &*rw.body;
        if !a.copy.is_empty() {
            return false;
        }
        let ty = a.result.clone();
        let Type::Shaped(t) = &ty else { return false };
        let mut shape = t.dims().unwrap_or_default();
        let mut dynamic: Vec<ValueId> = Vec::new();
        let mut sizes = a.dynamic_sizes.iter();
        for d in shape.iter_mut() {
            if *d != Dim::DYNAMIC {
                continue;
            }
            let Some(&v) = sizes.next() else { return false };
            match b.const_index(v).or_else(|| b.int_constant(v).map(|c| c as i64)) {
                Some(c) if c >= 0 => *d = c,
                _ => dynamic.push(v),
            }
        }
        let new_ty = Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(shape.iter().map(|d| Dim::from(*d)).collect()), ..*t.clone() }));
        if new_ty == ty {
            return false;
        }
        rw.set_before(op);
        let new = bufferization::AllocTensorOp { dynamic_sizes: dynamic, size_hint: a.size_hint.clone(), result: new_ty.clone(), ..a };
        let n = rw.emit(new);
        let nv = rw.body[n].results[0];
        let c = rw.emit(tensor::CastOp { source: nv, source_ty: new_ty, dest: ty, ..Default::default() });
        let cv = rw.body[c].results[0];
        rw.replace_op(op, &[cv]);
        true
    }
