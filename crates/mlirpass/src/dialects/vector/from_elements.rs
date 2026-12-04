
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::FromElementsOp)]
    fn from_elements_as_broadcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::FromElementsOp<'a>) -> bool {
        let b = &*rw.body;
        let e = &b[op].operands();
        if e.is_empty() || !e.iter().all(|v| *v == e[0]) {
            return false;
        }
        let (s, rt) = (e[0], b.result_ty(op));
        rw.replace_broadcast(op, s, rt)
    }

    #[rewrite(vector::FromElementsOp)]
    fn from_elements_to_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::FromElementsOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b.result_ty(op);
        let Some((rs, _)) = vshape(&rt) else { return false };
        let num: i64 = rs.iter().product();
        if num == 1 {
            return false;
        }
        let mut source = None;
        let mut combined = Vec::new();
        let mut expected = Vec::new();
        for (i, e) in b[op].operands().iter().enumerate() {
            let Some(ex) = b.def_of::<vector::ExtractOp>(*e) else { return false };
            let src = b[ex].operands()[0];
            if i == 0 {
                source = Some(src);
            } else if Some(src) != source {
                return false;
            }
            let pos = b.static_position(ex);
            let Some((shape, _)) = vshape(&b[src].ty).filter(|(shape, _)| shape.len() == pos.len()) else { return false };
            if i == 0 {
                let mut suffix = 1;
                let mut index = pos.len();
                while index > 0 && pos[index - 1] == 0 && suffix < num {
                    suffix *= shape[index - 1];
                    index -= 1;
                }
                if suffix != num {
                    return false;
                }
                expected = pos.clone();
                combined = pos[..index].to_vec();
            } else if expected != pos {
                return false;
            }
            for d in (0..expected.len()).rev() {
                expected[d] += 1;
                if expected[d] < shape[d] {
                    break;
                }
                expected[d] = 0;
            }
        }
        let Some(source) = source else { return false };
        rw.set_before(op);
        let x = rw.vextract_or_fold(source, &combined);
        rw.replace_shape_cast(op, x, rt)
    }
