
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(bufferization::ToBufferOp)]
    fn to_buffer_of_cast<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, to: bufferization::ToBufferOp<'a>) -> bool {
        let b = &*rw.body;
        let Some((_, c)) = b.def_as::<tensor::CastOp>(to.tensor) else { return false };
        let (src, src_ty) = (c.source, c.source_ty.clone());
        let Type::Shaped(st) = &src_ty else { return false };
        if st.shape.is_none() {
            return false;
        }
        let out = to.buffer.clone();
        let Type::Shaped(m) = &out else { return false };
        let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { shape: st.shape.clone(), elem: st.elem.clone(), ..*m.clone() }));
        rw.set_before(op);
        let n = rw.emit(bufferization::ToBufferOp { tensor: src, read_only: to.read_only, tensor_ty: src_ty.clone(), buffer: ty.clone(), ..Default::default() });
        let nv = rw.body[n].results[0];
        let c = rw.emit(memref::CastOp { source: nv, source_ty: ty, dest: out, ..Default::default() });
        let cv = rw.body[c].results[0];
        rw.replace_op(op, &[cv]);
        true
    }

    #[rewrite(bufferization::ToBufferOp)]
    fn to_buffer_to_tensor_folding<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, to: bufferization::ToBufferOp<'a>) -> bool {
        if rw.body.def_as::<bufferization::ToTensorOp>(to.tensor).is_none() {
            return false;
        }
        let o = crate::BufferizationOptions { buffer_alignment: 0, ..crate::BufferizationOptions::default() };
        rw.set_before(op);
        crate::fold_to_buffer_to_tensor(rw, &o, op)
    }
