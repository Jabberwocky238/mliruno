use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::infer_type_op_interface::ReifyRankedShapedTypeOpInterface;
use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::side_effect_interfaces::ConditionallySpeculatable;
use mlirformat::interfaces::types::{Ofr, Speculatability};
use mlirformat::interfaces::Implementations;
use mlirformat::tensor::{CastOp, CollapseShapeOp, ConcatOp, DimOp, EmptyOp, ExpandShapeOp, ExtractOp, ExtractSliceOp, FromElementsOp, GatherOp, GenerateOp, InsertOp, InsertSliceOp, PadOp, RankOp, ReshapeOp, ScatterOp, SplatOp};
use mlirformat::{AffineExpr, AffineMap, Attribute, Dim, Type};

use mlirformat::interfaces::destination_style_op_interface::DestinationStyleOpInterface;

use super::{dim_speculatability, dps_one, reify_one};

dps_one! {
    InsertOp<'a> => 1,
    InsertSliceOp<'a> => 1,
}
use crate::asm_names::fixed_result_name;
use crate::patterns::reshape::reassoc_of;
use crate::patterns::slice::ofr_mixed;
use crate::{Body, BodyCx, Dialect, DialectInliner, InlineAll, OpId, Rewriter};

pub struct TensorDialect;

impl Dialect for TensorDialect {
    fn namespace(&self) -> &str {
        "tensor"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::ArithCanon::materialize(value, ty).or_else(|| Body::complex_constant(value, ty))
    }

    fn implement(&self, i: &mut Implementations) {
        crate::casts::implement_tensor(i);
        crate::view_like::implement_tensor(i);
        crate::subsets::implement_tensor_subsets(i);
        mlirformat::implement!(i, BodyCx, InsertOp: DestinationStyleOpInterface);
        mlirformat::implement!(i, BodyCx, InsertSliceOp: DestinationStyleOpInterface);
        mlirformat::implement!(i, BodyCx, CastOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ConcatOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, DimOp: OpAsmOpInterface, ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, ExtractOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, FromElementsOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, GatherOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, InsertOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, GenerateOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, RankOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ReshapeOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, CollapseShapeOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, ExpandShapeOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, ExtractSliceOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, InsertSliceOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, PadOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, ScatterOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, SplatOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, EmptyOp: ReifyRankedShapedTypeOpInterface);
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: true })
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        Self::bufferizable_op(name)
    }
}

fixed_result_name! {
    CastOp => "cast", ConcatOp => "concat", DimOp => "dim", ExtractOp => "extracted", FromElementsOp => "from_elements",
    GatherOp => "gather", InsertOp => "inserted", GenerateOp => "generated", RankOp => "rank", ReshapeOp => "reshape",
    CollapseShapeOp => "collapsed", ExpandShapeOp => "expanded", ExtractSliceOp => "extracted_slice",
    InsertSliceOp => "inserted_slice", PadOp => "padded", ScatterOp => "scatter", SplatOp => "splat",
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for DimOp<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        dim_speculatability(b, self.index, &self.source_ty)
    }
}

reify_one! {
    EmptyOp => |o, _, dims| ofr_mixed(dims, &o.dynamic_sizes),
    GenerateOp => |o, _, dims| ofr_mixed(dims, &o.dynamic_extents),
    SplatOp => |o, _, dims| ofr_mixed(dims, &o.dynamic_sizes),
    ExpandShapeOp => |o, _, _| ofr_mixed(&o.static_output_shape.dense_values().unwrap_or_default(), &o.output_shape),
    ExtractSliceOp => |o, rw, dims| slice_sizes(o, rw.body, dims),
    InsertSliceOp => |o, rw, _| rw.mixed_sizes(o.dest),
    PadOp => |o, rw, dims| pad(o, rw, dims),
    CollapseShapeOp => |o, rw, dims| collapse(o, rw, dims),
    ConcatOp => |o, rw, dims| concat(o, rw, dims),
}

/// The sizes of `tensor.extract_slice`'s result: its sizes less the dropped unit dims
fn slice_sizes(o: &ExtractSliceOp<'_>, b: &Body<'_>, result: &[i64]) -> Vec<Ofr> {
    let sizes = ofr_mixed(&o.static_sizes.dense_values().unwrap_or_default(), &o.sizes);
    let mut at = 0;
    sizes
        .into_iter()
        .filter(|s| {
            let kept = b.ofr_int(*s) != Some(1) || result.get(at) == Some(&1);
            at += usize::from(kept);
            kept
        })
        .collect()
}

fn pad<'a>(o: &PadOp<'a>, rw: &mut Rewriter<'_, 'a>, result: &[i64]) -> Vec<Ofr> {
    let low = ofr_mixed(&o.static_low.dense_values().unwrap_or_default(), &o.low);
    let high = ofr_mixed(&o.static_high.dense_values().unwrap_or_default(), &o.high);
    let sum = AffineMap { dims: 3, syms: 0, results: vec![AffineExpr::Dim(0).add(AffineExpr::Dim(1)).add(AffineExpr::Dim(2))] };
    (0..result.len())
        .map(|i| {
            if result[i] != Dim::DYNAMIC {
                return Ofr::C(result[i]);
            }
            let d = rw.fold_dim(o.source, i);
            rw.composed_folded_apply(sum.clone(), &[Ofr::V(d), low[i], high[i]])
        })
        .collect()
}

fn concat<'a>(o: &ConcatOp<'a>, rw: &mut Rewriter<'_, 'a>, result: &[i64]) -> Vec<Ofr> {
    let dim = match &o.dim {
        Attribute::Int { lit, .. } => lit.trim().parse::<usize>().unwrap_or(0),
        _ => 0,
    };
    let inputs = &o.inputs;
    let shapes: Vec<Vec<i64>> = o.inputs_ty.iter().map(|t| t.dims().unwrap_or_default()).collect();
    (0..result.len())
        .map(|i| {
            if result[i] != Dim::DYNAMIC {
                return Ofr::C(result[i]);
            }
            if i == dim {
                let sum = (1..inputs.len()).fold(AffineExpr::Dim(0), |e, k| e.add(AffineExpr::Dim(k as u32)));
                let sizes: Vec<Ofr> = inputs.iter().map(|v| Ofr::V(rw.fold_dim(*v, i))).collect();
                let map = AffineMap { dims: inputs.len() as u32, syms: 0, results: vec![sum] };
                let r = rw.composed_folded_apply(map, &sizes);
                return Ofr::V(rw.value_of(r));
            }
            if let Some(c) = shapes.iter().map(|s| s[i]).find(|d| *d != Dim::DYNAMIC) {
                return Ofr::V(rw.value_of(Ofr::C(c)));
            }
            let k = rw.value_of(Ofr::C(i as i64));
            let d = rw.emit(DimOp::new(inputs[0], k, o.inputs_ty[0].clone(), Type::Index, Type::Index));
            Ofr::V(rw.body[d].results[0])
        })
        .collect()
}

fn collapse<'a>(o: &CollapseShapeOp<'a>, rw: &mut Rewriter<'_, 'a>, result: &[i64]) -> Vec<Ofr> {
    let groups = reassoc_of(&o.reassociation);
    (0..result.len())
        .map(|i| {
            if result[i] != Dim::DYNAMIC {
                return Ofr::C(result[i]);
            }
            let group = &groups[i];
            let (start, end) = (*group.first().expect("a group") as usize, *group.last().expect("a group") as usize);
            let mut expr: Option<AffineExpr> = None;
            let mut operands = Vec::new();
            for d in start..=end {
                operands.push(Ofr::V(rw.fold_dim(o.src, d)));
                let s = AffineExpr::Sym((d - start) as u32);
                expr = Some(match expr {
                    Some(e) => e.mul(s),
                    None => s,
                });
            }
            let map = AffineMap { dims: 0, syms: (end - start + 1) as u32, results: vec![expr.expect("a non-empty group")] };
            Ofr::V(rw.composed_apply(map, &operands))
        })
        .collect()
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use mlirformat::{affine_ops, linalg};
    use mlirformat::{bufferization, linalg_hand, memref, tensor};
    use crate::patterns::slice::ofr_dropped;
    use crate::patterns::slice::ofr_subview_type;
    use mlirformat::interfaces::types::Ofr;
    use alloc::vec;
    use alloc::vec::Vec;

    use mlirformat::{Dim, Error, Type};

    use super::TensorDialect;
    use crate::{buffer_of, buffer_type, replace_with_buffers, AliasingValue, AnalysisState, Body, Bufferizable, BufferizationOptions, MemrefLayout, MemrefReshape, OpId, RegionId, Rewriter, ValueId};
use mlirformat::interfaces::types::{Operand};
    use mlirformat::{AffineExpr, AffineMap};

    struct Cast;
    struct Collapse;
    struct Expand;
    struct Query;
    struct Empty;
    struct ExtractSlice;
    struct Extract;
    struct FromElements;
    struct Insert;
    struct InsertSlice;

    impl TensorDialect {
        pub(crate) fn bufferizable_op(name: &str) -> Option<&'static dyn Bufferizable> {
            Some(match name {
                "tensor.cast" => &Cast,
                "tensor.collapse_shape" => &Collapse,
                "tensor.expand_shape" => &Expand,
                "tensor.dim" | "tensor.rank" => &Query,
                "tensor.empty" => &Empty,
                "tensor.extract_slice" => &ExtractSlice,
                "tensor.extract" => &Extract,
                "tensor.from_elements" => &FromElements,
                "tensor.insert" => &Insert,
                "tensor.insert_slice" => &InsertSlice,
                "tensor.parallel_insert_slice" => &ParallelInsertSlice,
                "tensor.generate" => &Generate,
                "tensor.splat" => &Splat,
                "tensor.concat" => &Concat,
                "tensor.pad" => &Pad,
                "tensor.reshape" => &Reshape,
                _ => return None,
            })
        }
    }

    /// The op struct `T` of `operands` and result type `ty`, replacing `op`'s buffers
    fn space_of<'a>(of: &Type<'a>) -> Option<mlirformat::Attribute<'a>> {
        match of {
            Type::Shaped(m) => m.extras.iter().find(|a| !a.is_layout()).cloned(),
            _ => None,
        }
    }

    impl Bufferizable for Cast {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, _): Operand) -> Vec<AliasingValue> {
            vec![AliasingValue::equivalent(b[op].results[0])]
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let src = b[op].operands()[0];
            let sb = crate::buffer_type_in(o, b, src, stack)?;
            let space = space_of(&sb);
            let (Type::Shaped(st), Type::Shaped(rt), Type::Shaped(sm)) = (&b[src].ty, &b[v].ty, &sb) else { return Err(Error("expected tensors".into())) };
            if st.shape.is_none() || rt.shape.is_none() {
                return Ok(BufferizationOptions::fully_dynamic(rt, space));
            }
            let layout = sm.extras.iter().find(|a| a.is_layout()).cloned();
            Ok(BufferizationOptions::memref(rt, layout, space))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let src = rw.body[op].operands()[0];
            let buffer = buffer_of(rw, o, src)?;
            let ty = buffer_type(o, rw.body, rw.body[op].results[0])?;
            if rw.body[buffer].ty == ty {
                replace_with_buffers(rw, op, &[buffer]);
            } else {
                { let v = rw.put(memref::CastOp { source: buffer, source_ty: rw.body[buffer].ty.clone(), dest: ty, ..Default::default() }); replace_with_buffers(rw, op, &[v]) };
            }
            Ok(())
        }
    }

    impl Bufferizable for Collapse {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, _): Operand) -> Vec<AliasingValue> {
            vec![AliasingValue::equivalent(b[op].results[0])]
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let sb = crate::buffer_type_in(o, b, b[op].operands()[0], stack)?;
            let Type::Shaped(sm) = &sb else { return Err(Error("expected a memref".into())) };
            let groups = b.reassociation(op);
            if !sm.guaranteed_collapsible(&groups) {
                let Type::Shaped(rt) = &b[v].ty else { return Err(Error("expected a tensor".into())) };
                return Ok(BufferizationOptions::identity(rt, space_of(&sb)));
            }
            sm.collapsed(&groups).ok_or_else(|| Error("cannot collapse".into()))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let src = rw.body[op].operands()[0];
            let mut buffer = buffer_of(rw, o, src)?;
            let groups = rw.body.reassociation(op);
            let reassociation = rw.body[op].get("reassociation").expect("a reassociation");
            let Type::Shaped(bt) = rw.body[buffer].ty.clone() else { return Err(Error("expected a memref".into())) };
            let Type::Shaped(rt) = rw.body[rw.body[op].results[0]].ty.clone() else { return Err(Error("expected a tensor".into())) };
            if rt.dims().is_some_and(|d| d.is_empty()) {
                let layout = if bt.identity_layout() {
                    None
                } else {
                    let (_, offset) = bt.strides_and_offset().ok_or_else(|| Error("no strides".into()))?;
                    Some(mlirformat::StridedLayout { strides: Vec::new(), offset }.into())
                };
                let space = space_of(&rw.body[buffer].ty);
                let ty = BufferizationOptions::memref(&rt, layout, space);
                let bty = rw.body[buffer].ty.clone();
            let v = rw.put(memref::CollapseShapeOp { src: buffer, reassociation, src_ty: bty, result: ty, ..Default::default() });
            replace_with_buffers(rw, op, &[v]);
                return Ok(());
            }
            if !bt.guaranteed_collapsible(&groups) {
                let state = AnalysisState::new(o);
                let alloc = state.allocate_tensor_for(rw, src, true)?;
                let Type::Shaped(st) = rw.body[src].ty.clone() else { return Err(Error("expected a tensor".into())) };
                let mty = BufferizationOptions::identity(&st, space_of(&rw.body[buffer].ty));
                let t = rw.emit(bufferization::ToBufferOp { tensor: alloc, tensor_ty: rw.body[alloc].ty.clone(), buffer: mty, ..Default::default() });
                buffer = rw.body[t].results[0];
            }
            let Type::Shaped(bt) = rw.body[buffer].ty.clone() else { return Err(Error("expected a memref".into())) };
            let ty = bt.collapsed(&groups).ok_or_else(|| Error("cannot collapse".into()))?;
            let bty = rw.body[buffer].ty.clone();
            let v = rw.put(memref::CollapseShapeOp { src: buffer, reassociation, src_ty: bty, result: ty, ..Default::default() });
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    impl Bufferizable for Expand {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i == 0 { vec![AliasingValue::equivalent(b[op].results[0])] } else { Vec::new() }
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let sb = crate::buffer_type_in(o, b, b[op].operands()[0], stack)?;
            let Type::Shaped(sm) = &sb else { return Err(Error("expected a memref".into())) };
            sm.expanded(&b[v].ty.dims().unwrap_or_default(), &b.reassociation(op)).ok_or_else(|| Error("cannot expand".into()))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let e = rw.body[op].typed::<tensor::ExpandShapeOp>().ok_or_else(|| Error("expected a tensor.expand_shape".into()))?.clone();
            let buffer = buffer_of(rw, o, e.src)?;
            let shape = e.result.dims().unwrap_or_default();
            let Type::Shaped(bt) = rw.body[buffer].ty.clone() else { return Err(Error("expected a memref".into())) };
            let ty = bt.expanded(&shape, &rw.body.reassociation(op)).ok_or_else(|| Error("cannot expand".into()))?;
            let src_ty = rw.body[buffer].ty.clone();
            let v = rw.put(memref::ExpandShapeOp { src: buffer, output_shape: e.output_shape, reassociation: e.reassociation, static_output_shape: e.static_output_shape, src_ty, output_shape_ty: e.output_shape_ty, result: ty, ..Default::default() });
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    impl Bufferizable for Query {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let src = rw.body[op].operands()[0];
            let buffer = buffer_of(rw, o, src)?;
            let bt = rw.body[buffer].ty.clone();
            let v = match rw.body[op].typed::<tensor::DimOp>() {
                Some(d) => {
                    let index = d.index;
                    rw.put(memref::DimOp { source: buffer, index, source_ty: bt, index_ty: Type::Index, result: Type::Index, ..Default::default() })
                }
                None => rw.put(memref::RankOp { memref: buffer, memref_ty: bt, result: Type::Index, ..Default::default() }),
            };
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    impl Bufferizable for Empty {
        fn to_allocation(&self, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn result_writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: ValueId) -> bool {
            false
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let r = rw.body[op].results[0];
            if rw.body[r].uses.is_empty() {
                rw.erase_op(op);
                return Ok(());
            }
            let t = AnalysisState::new(o).allocate_tensor_for(rw, r, false)?;
            rw.replace_op(op, &[t]);
            Ok(())
        }
    }

    impl Bufferizable for ExtractSlice {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i == 0 { vec![AliasingValue::unknown(b[op].results[0], true)] } else { Vec::new() }
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let sb = crate::buffer_type_in(o, b, b[op].operands()[0], stack)?;
            Ok(rank_reduced_subview(b, &sb, &b[v].ty.dims().unwrap_or_default(), &b.slice_lists(op)))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let lists = rw.body.slice_lists(op);
            let src = rw.body[op].operands()[0];
            let buffer = buffer_of(rw, o, src)?;
            let ty = buffer_type(o, rw.body, rw.body[op].results[0])?;
            let s = rw.emit(crate::patterns::slice::subview(&rw.body, buffer, &lists, ty));
            let v = rw.body[s].results[0];
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    fn rank_reduced_subview<'a>(_: &Body<'a>, src: &Type<'a>, shape: &[i64], lists: &[Vec<Ofr>; 3]) -> Type<'a> {
        let Type::Shaped(s) = src else { return src.clone() };
        let rank = lists[1].len();
        let dropped = if shape.len() >= rank { vec![false; rank] } else { ofr_dropped(&lists[1], shape) };
        ofr_subview_type(s, &lists[0], &lists[1], &lists[2], &dropped).unwrap_or_else(|| src.clone())
    }

    impl Bufferizable for Extract {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let src = rw.body[op].operands()[0];
            let buffer = buffer_of(rw, o, src)?;
            let indices = rw.body[op].operands()[1..].to_vec();
            let ty = rw.body.result_ty(op);
            let bty = rw.body[buffer].ty.clone();
            let v = rw.put(memref::LoadOp { memref: buffer, indices, memref_ty: bty, indices_ty: Type::Index, result: ty, ..Default::default() });
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    impl Bufferizable for FromElements {
        fn to_allocation(&self, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let r = rw.body[op].results[0];
            let shape = rw.body[r].ty.dims().unwrap_or_default();
            let t = AnalysisState::new(o).allocate_tensor_for(rw, r, false)?;
            let ty = buffer_type(o, rw.body, t)?;
            let m = rw.emit(bufferization::ToBufferOp { tensor: t, tensor_ty: rw.body[t].ty.clone(), buffer: ty, ..Default::default() });
            let buffer = rw.body[m].results[0];
            let elements = rw.body[op].operands().to_vec();
            if !elements.is_empty() {
                if shape.is_empty() {
                    rw.emit(memref::StoreOp { value: elements[0], memref: buffer, value_ty: rw.body[elements[0]].ty.clone(), memref_ty: rw.body[buffer].ty.clone(), indices_ty: Type::Index, ..Default::default() });
                } else {
                    let max = *shape.iter().max().expect("a shape");
                    let constants: Vec<ValueId> = (0..max).map(|i| rw.value_of(Ofr::C(i))).collect();
                    let mut indices = vec![constants[0]; shape.len()];
                    let mut it = elements.into_iter();
                    stores(rw, 0, buffer, &shape, &constants, &mut it, &mut indices);
                }
            }
            replace_with_buffers(rw, op, &[buffer]);
            Ok(())
        }
    }

    fn store(rw: &mut Rewriter<'_, '_>, value: ValueId, buffer: ValueId, indices: &[ValueId]) {
        let (vty, bty) = (rw.body[value].ty.clone(), rw.body[buffer].ty.clone());
        rw.emit(memref::StoreOp { value, memref: buffer, indices: indices.to_vec(), value_ty: vty, memref_ty: bty, indices_ty: Type::Index, ..Default::default() });
    }

    fn stores(rw: &mut Rewriter<'_, '_>, dim: usize, buffer: ValueId, shape: &[i64], constants: &[ValueId], it: &mut impl Iterator<Item = ValueId>, indices: &mut Vec<ValueId>) {
        if dim == shape.len() - 1 {
            for i in 0..shape[dim] as usize {
                *indices.last_mut().expect("an index") = constants[i];
                let e = it.next().expect("an element");
                store(rw, e, buffer, indices);
            }
            return;
        }
        for i in 0..shape[dim] as usize {
            indices[dim] = constants[i];
            stores(rw, dim + 1, buffer, shape, constants, it, indices);
        }
    }

    impl Bufferizable for Insert {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 1
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i == 1 { vec![AliasingValue::equivalent(b[op].results[0])] } else { Vec::new() }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let dest = rw.body[op].operands()[1];
            let buffer = buffer_of(rw, o, dest)?;
            let scalar = rw.body[op].operands()[0];
            let indices = rw.body[op].operands()[2..].to_vec();
            store(rw, scalar, buffer, &indices);
            replace_with_buffers(rw, op, &[buffer]);
            Ok(())
        }
    }

    struct ParallelInsertSlice;

    impl Bufferizable for ParallelInsertSlice {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 0
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 1
        }

        fn resolve_conflicts(&self, _: &mut Rewriter<'_, '_>, _: &AnalysisState<'_>, _: OpId) -> Result<(), Error> {
            Ok(())
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let parent = rw.body.parent_op(op).ok_or_else(|| Error("expected a parallel combining parent".into()))?;
            rw.set_before(parent);
            let lists = rw.body.slice_lists(op);
            let (src, dest) = (rw.body[op].operands()[0], rw.body[op].operands()[1]);
            let dst = buffer_of(rw, o, dest)?;
            let sb = buffer_of(rw, o, src)?;
            let shape = rw.body[src].ty.dims().unwrap_or_default();
            let ty = rank_reduced_subview(rw.body, &rw.body[dst].ty.clone(), &shape, &lists);
            let s = rw.emit(crate::patterns::slice::subview(&rw.body, dst, &lists, ty));
            let sv = rw.body[s].results[0];
            rw.mem_cpy(sb, sv);
            rw.erase_op(op);
            Ok(())
        }
    }

    struct Generate;
    struct Splat;
    struct Concat;
    struct Pad;
    struct Reshape;

    impl Rewriter<'_, '_> {
        fn map_into(&mut self, dest: ValueId) -> (OpId, crate::BlockId) {
            let ty = self.body[dest].ty.clone();
            let elem = match &ty {
                Type::Shaped(t) => (*t.elem).clone(),
                _ => ty.clone(),
            };
            let loc = self.body[dest].loc.clone();
            let m = { let __region_mapper = self.new_region(); self.emit_with(alloc::boxed::Box::new(linalg_hand::Map { init: dest, mapper: __region_mapper, init_ty: self.body[dest].ty.clone(), result: alloc::vec![ty], ..Default::default() }), |b, o| {
                let r = b.add_region(o);
                b.add_block(r, &[(elem, loc)]);
            }) };
            let blk = self.body[self.body[m].regions()[0]].blocks[0];
            (m, blk)
        }

        fn lower_generate_like(&mut self, dest: ValueId, body: RegionId) -> ValueId {
            let (m, blk) = self.map_into(dest);
            let rank = self.body[dest].ty.dims().unwrap_or_default().len();
            self.set_start(blk);
            let indices: Vec<ValueId> = (0..rank)
                .map(|d| {
                    self.put(linalg::IndexOp { dim: mlirformat::Attribute::i64(d as i64), result: Type::Index, ..Default::default() })
                })
                .collect();
            let from = self.body[body].blocks[0];
            self.merge_blocks(from, blk, &indices);
            let y = self.body.last_op(blk).expect("a terminator");
            let v = self.body[y].operands()[0];
            self.replace_by(y, linalg_hand::Yield { values: alloc::vec![v], values_ty: alloc::vec![self.body[v].ty.clone()], ..Default::default() });
            self.body[m].results[0]
        }
    }

    fn no_memory_space(o: &BufferizationOptions, b: &Body<'_>, op: OpId) -> Result<(), Error> {
        match &b[b[op].results[0]].ty {
            Type::Shaped(t) if o.default_memory_space(t).flatten().is_some() => Err(Error(alloc::format!("'{}' op memory space not implemented yet", b[op].name()))),
            _ => Ok(()),
        }
    }

    impl Bufferizable for Generate {
        fn to_allocation(&self, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            no_memory_space(o, rw.body, op)?;
            let t = AnalysisState::new(o).allocate_tensor_for(rw, rw.body[op].results[0], false)?;
            let r = rw.lower_generate_like(t, rw.body[op].regions()[0]);
            rw.replace_op(op, &[r]);
            Ok(())
        }
    }

    impl Bufferizable for Splat {
        fn to_allocation(&self, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let t = AnalysisState::new(o).allocate_tensor_for(rw, rw.body[op].results[0], false)?;
            no_memory_space(o, rw.body, op)?;
            let saved = rw.ip;
            let (m, blk) = rw.map_into(t);
            rw.set_start(blk);
            let v = rw.body[op].operands()[0];
            rw.emit(linalg_hand::Yield { values: alloc::vec![v], values_ty: alloc::vec![rw.body[v].ty.clone()], ..Default::default() });
            rw.ip = saved;
            let r = rw.body[m].results[0];
            rw.replace_op(op, &[r]);
            Ok(())
        }
    }

    impl Bufferizable for Concat {
        fn to_allocation(&self, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let t = AnalysisState::new(o).allocate_tensor_for(rw, rw.body[op].results[0], false)?;
            no_memory_space(o, rw.body, op)?;
            let Type::Shaped(rt) = rw.body[rw.body[op].results[0]].ty.clone() else { return Err(Error("expected a tensor".into())) };
            let mty = BufferizationOptions::memref(&rt, None, None);
            let m = rw.emit(bufferization::ToBufferOp { tensor: t, tensor_ty: rw.body[t].ty.clone(), buffer: mty.clone(), ..Default::default() });
            let dst = rw.body[m].results[0];
            let dim = match rw.body[op].get("dim") {
                Some(mlirformat::Attribute::Int { lit, .. }) => lit.trim().parse::<usize>().unwrap_or(0),
                _ => 0,
            };
            let rank = rt.dims().unwrap_or_default().len();
            let mut offsets = vec![Ofr::C(0); rank];
            let strides = vec![Ofr::C(1); rank];
            let mut sizes = rw.mixed_sizes(dst);
            let sum = AffineMap { dims: 0, syms: 2, results: vec![AffineExpr::Sym(0).add(AffineExpr::Sym(1))] };
            let mut at = Ofr::C(0);
            for input in rw.body[op].operands().to_vec() {
                let src = buffer_of(rw, o, input)?;
                offsets[dim] = at;
                let size = rw.mixed_size(src, dim);
                sizes[dim] = size;
                let lists = [offsets.clone(), sizes.clone(), strides.clone()];
                let shape = rw.body[input].ty.dims().unwrap_or_default();
                let ty = rank_reduced_subview(rw.body, &mty, &shape, &lists);
                let s = rw.emit(crate::patterns::slice::subview(&rw.body, dst, &lists, ty));
                let sv = rw.body[s].results[0];
                rw.mem_cpy(src, sv);
                at = rw.composed_folded_apply(sum.clone(), &[at, size]);
            }
            replace_with_buffers(rw, op, &[dst]);
            Ok(())
        }
    }

    impl Bufferizable for Pad {
        fn to_allocation(&self, _: &Body<'_>, _: ValueId) -> bool {
            true
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let src = crate::buffer_type_in(o, b, b[op].operands()[0], stack)?;
            let space = match &src {
                Type::Shaped(m) => m.extras.iter().find(|a| !a.is_layout()).cloned(),
                _ => None,
            };
            let Type::Shaped(t) = &b[v].ty else { return Err(Error("expected a tensor".into())) };
            Ok(BufferizationOptions::memref(t, None, space))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let src = rw.body[op].operands()[0];
            let r = rw.body[op].results[0];
            let shape = rw.body[r].ty.dims().unwrap_or_default();
            let [low, high] = rw.body.pad_lists(op);
            let sum = AffineMap { dims: 0, syms: 3, results: vec![AffineExpr::Sym(0).add(AffineExpr::Sym(1)).add(AffineExpr::Sym(2))] };
            for (i, d) in shape.iter().enumerate() {
                if *d != Dim::DYNAMIC {
                    continue;
                }
                let k = rw.value_of(Ofr::C(i as i64));
                let dim = rw.emit(tensor::DimOp { source: src, index: k, source_ty: rw.body[src].ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() });
                let sd = rw.body[dim].results[0];
                let (l, h) = (rw.value_of(low[i]), rw.value_of(high[i]));
                rw.emit_or_fold(affine_ops::Apply { map_operands: alloc::vec![sd, l, h], map: mlirformat::Attribute::from(&sum), operands_ty: rw.body[sd].ty.clone(), result: Type::Index, ..Default::default() });
            }
            let t = AnalysisState::new(o).allocate_tensor_for(rw, r, false)?;
            let filled = rw.lower_generate_like(t, rw.body[op].regions()[0]);
            rw.set_before(op);
            let sizes = rw.mixed_sizes(src);
            let strides = vec![Ofr::C(1); sizes.len()];
            let lists = [low, sizes, strides];
            let _ty = rw.body[r].ty.clone();
            rw.replace_by(op, crate::patterns::slice::insert_slice(&rw.body, src, filled, &lists));
            Ok(())
        }
    }

    impl Bufferizable for Reshape {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 1
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i == 0 { vec![AliasingValue::equivalent(b[op].results[0])] } else { Vec::new() }
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let op = b.owner_of(v);
            let src = crate::buffer_type_in(o, b, b[op].operands()[0], stack)?;
            let space = match &src {
                Type::Shaped(m) => m.extras.iter().find(|a| !a.is_layout()).cloned(),
                _ => None,
            };
            let Type::Shaped(t) = &b[v].ty else { return Err(Error("expected a tensor".into())) };
            Ok(BufferizationOptions::identity(t, space))
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let (source, shape) = (rw.body[op].operands()[0], rw.body[op].operands()[1]);
            let mut src = buffer_of(rw, o, source)?;
            let sh = buffer_of(rw, o, shape)?;
            let ty = buffer_type(o, rw.body, rw.body[op].results[0])?;
            if let Type::Shaped(m) = rw.body[src].ty.clone()
                && m.shape.is_some()
                && m.extras.iter().any(|a| a.is_layout())
            {
                let t = AnalysisState::new(o).allocate_tensor_for(rw, source, true)?;
                let space = m.extras.iter().find(|a| !a.is_layout()).cloned();
                let mty = BufferizationOptions::memref(&m, None, space);
                let c = rw.emit(bufferization::ToBufferOp { tensor: t, tensor_ty: rw.body[t].ty.clone(), buffer: mty, ..Default::default() });
                src = rw.body[c].results[0];
            }
            let n = rw.emit(memref::ReshapeOp { source: src, shape: sh, source_ty: rw.body[src].ty.clone(), shape_ty: rw.body[sh].ty.clone(), result: ty, ..Default::default() });
            let v = rw.body[n].results[0];
            replace_with_buffers(rw, op, &[v]);
            Ok(())
        }
    }

    impl Bufferizable for InsertSlice {
        fn reads(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> bool {
            if i == 0 {
                return true;
            }
            let [offsets, sizes, strides] = b.slice_lists(op);
            let dest = b[b[op].operands()[1]].ty.dims().unwrap_or_default();
            let covers = offsets.iter().all(|o| b.ofr_int(*o) == Some(0))
                && sizes.len() == dest.len()
                && sizes.iter().zip(&dest).all(|(s, d)| *d != Dim::DYNAMIC && b.ofr_int(*s) == Some(*d))
                && strides.iter().all(|s| b.ofr_int(*s) == Some(1));
            !covers
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, (_, i): Operand) -> bool {
            i == 1
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            if i == 1 { vec![AliasingValue::equivalent(b[op].results[0])] } else { Vec::new() }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let lists = rw.body.slice_lists(op);
            let (src, dest) = (rw.body[op].operands()[0], rw.body[op].operands()[1]);
            let dst = buffer_of(rw, o, dest)?;
            let shape = rw.body[src].ty.dims().unwrap_or_default();
            let ty = rank_reduced_subview(rw.body, &rw.body[dst].ty.clone(), &shape, &lists);
            let s = rw.emit(crate::patterns::slice::subview(&rw.body, dst, &lists, ty));
            let sv = rw.body[s].results[0];
            let sb = buffer_of(rw, o, src)?;
            rw.mem_cpy(sb, sv);
            replace_with_buffers(rw, op, &[dst]);
            Ok(())
        }
    }
}
