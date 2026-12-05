
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::ExpandShapeOp)]
    fn convert_to_static_expand_shape<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExpandShapeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cast) = b.foldable_cast(b[op].operands()[0]) else { return false };
        let cast_src = (b[b[cast].operands()[0]].ty).dims().unwrap_or_default();
        let r = b.reassociation(op);
        let rt = b[b[op].results[0]].ty.clone();
        let mut out = rt.dims().unwrap_or_default();
        let mut dynamic = Vec::new();
        let it_operands = b[op].operands();
        let mut it = it_operands[1..].iter();
        for (in_dim, g) in r.iter().enumerate() {
            for od in g {
                if out[*od as usize] != Dim::DYNAMIC {
                    continue;
                }
                let v = *it.next().expect("dynamic output size");
                if cast_src[in_dim] == Dim::DYNAMIC {
                    dynamic.push(v);
                    continue;
                }
                match b.constant_of(v).and_then(|a| Const::try_from(&a).ok()).filter(|c| !c.elements).and_then(|c| c.as_int()) {
                    Some(c) => out[*od as usize] = c.signed() as i64,
                    None => dynamic.push(v),
                }
            }
        }
        if b[op].operands().len() - 1 == dynamic.len() {
            return false;
        }
        let src_ty = b[b[op].operands()[0]].ty.clone();
        let elem = src_ty.element_type().clone();
        let mut input = vec![1i64; src_ty.dims().map_or(0, |d| d.len())];
        for (i, d) in input.iter_mut().enumerate() {
            for od in &r[i] {
                let o = out[*od as usize];
                if o == Dim::DYNAMIC {
                    *d = Dim::DYNAMIC;
                    break;
                }
                *d *= o;
            }
        }
        let mut dyn_it = dynamic.into_iter();
        let shape: Vec<Ofr> = out.iter().map(|d| if *d == Dim::DYNAMIC { Ofr::V(dyn_it.next().expect("dynamic")) } else { Ofr::C(*d) }).collect();
        let src = b[op].operands()[0];
        rw.set_before(op);
        let cin = rw.tensor_cast(src, Tn::tensor(&input, elem.clone(), Vec::new()));
        let n = rw.put(expand_shape(rw.body, cin, &r, &shape, Tn::tensor(&out, elem, Vec::new())));
        rw.replace_with_cast(op, n, rt);
        true
    }

    #[rewrite(tensor::ExpandShapeOp)]
    fn expand_with_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExpandShapeOp<'a>) -> bool {
        reshape_with_constant(rw, op)
    }

    #[rewrite(tensor::ExpandShapeOp)]
    fn expand_with_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExpandShapeOp<'a>) -> bool {
        reshape_with_splat(rw, op)
    }

    #[rewrite(tensor::ExpandShapeOp)]
    fn expand_with_from_elements<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ExpandShapeOp<'a>) -> bool {
        reshape_with_from_elements(rw, op)
    }
