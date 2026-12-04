
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(shape::RankOp)]
    fn rank_shape_of<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::RankOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(s) = b.def_of::<shape::ShapeOfOp>(b[op].operands()[0]) else { return false };
        let arg = &b[b[s].operands()[0]].ty;
        let (Type::Shaped(st), Some(d)) = (arg, arg.dims()) else { return false };
        if st.kind != ShapedKind::Tensor {
            return false;
        }
        let rank = Shp::index(d.len() as i64);
        let rt = b[b[op].results[0]].ty.clone();
        match &rt {
            Type::Index => rw.replace_by(op, arith::Constant { value: rank, result: rt, ..Default::default() }),
            t if Shp::is(t, "size") => rw.replace_by(op, shape::ConstSizeOp { value: rank, result: rt, ..Default::default() }),
            _ => return false,
        };
        true
    }
