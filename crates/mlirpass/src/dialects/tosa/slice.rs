
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::SliceOp)]
    fn concat_slice_optimization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::SliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(concat) = b.def_of::<tosa::ConcatOp>(b[op].operands()[0]) else { return false };
        if !Tf::is_static(&b[b[concat].results[0]].ty) {
            return false;
        }
        let axis = match b[concat].get("axis") {
            Some(Attribute::Int { lit, .. }) => lit.parse::<usize>().ok(),
            _ => None,
        };
        let (Some(axis), Some(mut starts), Some(sizes)) = (axis, Tf::ints_of(b, b[op].operands()[1]), Tf::ints_of(b, b[op].operands()[2])) else { return false };
        if axis >= starts.len().min(sizes.len()) {
            return false;
        }
        let mut found = None;
        for input in b[concat].operands() {
            let Some(dim) = dims_of(b, input).filter(|d| d.iter().all(Option::is_some)).and_then(|d| *d.get(axis)?) else { return false };
            if starts[axis] >= 0 && starts[axis] + sizes[axis] <= dim {
                found = Some(input);
                break;
            }
            starts[axis] -= dim;
        }
        let Some(input) = found else { return false };
        let ty = b[b[op].results[0]].ty.clone();
        rw.set_before(op);
        let start = const_shape(rw, &starts);
        let size = const_shape(rw, &sizes);
        rw.replace_by(op, tosa::SliceOp { input1: input, start, size, input1_ty: rw.body[input].ty.clone(), start_ty: rw.body[start].ty.clone(), size_ty: rw.body[size].ty.clone(), output: ty, ..Default::default() });
        true
    }

    #[rewrite(tosa::SliceOp)]
    fn pad_slice_optimization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::SliceOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(pad) = b.def_of::<tosa::PadOp>(b[op].operands()[0]) else { return false };
        if b[b[pad].results[0]].uses.len() != 1 {
            return false;
        }
        let input = b[pad].operands()[0];
        let (Some(dims), Some(_)) = (dims_of(b, input), dims_of(b, b[pad].results[0])) else { return false };
        let (Some(paddings), Some(starts), Some(sizes)) = (Tf::ints_of(b, b[pad].operands()[1]), Tf::ints_of(b, b[op].operands()[1]), Tf::ints_of(b, b[op].operands()[2])) else { return false };
        let rank = dims.len();
        if paddings.len() < 2 * rank || starts.len() < rank || sizes.len() < rank || dims.iter().enumerate().any(|(i, d)| d.is_none() && (starts[i] != 0 || sizes[i] != -1)) {
            return false;
        }
        let mut new_starts = alloc::vec![0i64; rank];
        let mut new_paddings = alloc::vec![0i64; 2 * rank];
        let mut shape = alloc::vec![Dim::Dynamic; rank];
        let mut updated = false;
        for (i, d) in dims.iter().enumerate() {
            let (lo, hi, start) = (paddings[2 * i], paddings[2 * i + 1], starts[i]);
            let end = start + sizes[i];
            let Some(dim) = *d else {
                (new_paddings[2 * i], new_paddings[2 * i + 1], new_starts[i]) = (lo, hi, start);
                continue;
            };
            if start < 0 || end > lo + dim + hi {
                return false;
            }
            new_starts[i] = (start - lo).max(0);
            let (new_lo, new_hi) = ((lo - start).max(0), (end - (lo + dim)).max(0));
            (new_paddings[2 * i], new_paddings[2 * i + 1]) = (new_lo, new_hi);
            updated |= new_starts[i] != start || new_lo != lo || new_hi != hi;
            shape[i] = Dim::Static(new_lo + dim + new_hi);
        }
        if !updated {
            return false;
        }
        let pad_ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlirformat::ShapedKind::Tensor, shape: Some(shape), elem: b[input].ty.element_type().clone().into(), extras: Vec::new() }));
        let (pad_const, size, ty) = (b[pad].operands()[2], b[op].operands()[2], b[b[op].results[0]].ty.clone());
        rw.set_before(op);
        let paddings = const_shape(rw, &new_paddings);
        let new_pad = rw.emit(tosa::PadOp { input1: input, padding: paddings, pad_const, input1_ty: rw.body[input].ty.clone(), padding_ty: rw.body[paddings].ty.clone(), pad_const_ty: rw.body[pad_const].ty.clone(), output: pad_ty, ..Default::default() });
        let new_pad = rw.body[new_pad].results[0];
        let start = const_shape(rw, &new_starts);
        rw.replace_by(op, tosa::SliceOp { input1: new_pad, start, size, input1_ty: rw.body[new_pad].ty.clone(), start_ty: rw.body[start].ty.clone(), size_ty: rw.body[size].ty.clone(), output: ty, ..Default::default() });
        true
    }

    #[rewrite(tosa::SliceOp)]
    fn slice_dynamic_size_canonicalization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::SliceOp<'a>) -> bool {
        let b = &*rw.body;
        let (Some(mut sizes), Some(out)) = (Tf::ints_of(b, b[op].operands()[2]), dims_of(b, b[op].results[0])) else { return false };
        let mut replace = false;
        for (s, d) in sizes.iter_mut().zip(&out) {
            if let (-1, Some(d)) = (*s, d) {
                (*s, replace) = (*d, true);
            }
        }
        if !replace {
            return false;
        }
        let (input, start, ty) = (b[op].operands()[0], b[op].operands()[1], b[b[op].results[0]].ty.clone());
        rw.set_before(op);
        let size = const_shape(rw, &sizes);
        rw.replace_by(op, tosa::SliceOp { input1: input, start, size, input1_ty: rw.body[input].ty.clone(), start_ty: rw.body[start].ty.clone(), size_ty: rw.body[size].ty.clone(), output: ty, ..Default::default() });
        true
    }
