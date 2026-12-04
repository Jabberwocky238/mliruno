
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::BroadcastOp)]
    fn broadcast_to_shape_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::BroadcastOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let rt = b.result_ty(op);
        let (Some((ss, _)), Some((ds, _))) = (vshape(&b[src].ty), vshape(&rt)) else { return false };
        if ss.iter().product::<i64>() != ds.iter().product::<i64>() {
            return false;
        }
        rw.replace_by(op, vector::ShapeCastOp { source: src, source_ty: rw.body[src].ty.clone(), result: rt, ..Default::default() });
        true
    }

    #[rewrite(vector::BroadcastOp)]
    fn broadcast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::BroadcastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<vector::BroadcastOp>(b[op].operands()[0]) else { return false };
        let (s, rt) = (b[inner].operands()[0], b.result_ty(op));
        rw.replace_broadcast(op, s, rt)
    }
