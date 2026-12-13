//! `convert-vector-to-arm-sme` (upstream `VectorToArmSME.cpp`): vector ops on SME tile types
//! (`vector<[N]x[N]xT>`) made ArmSME ops: transfer reads / writes and loads / stores as tile loads
//! / stores (a transposing permutation as the vertical layout), broadcasts as loops inserting a
//! 1-d broadcast into each slice, transposes through a vertical load (of a single-use transfer
//! read, or of a stack buffer), outer products (masked by a create_mask, too), extracts / inserts
//! of slices, prints slice by slice, transfer writes of extracted slices as slice stores, and an
//! extract of a 2-d scalable create_mask as `arm_sve.psel`

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, ApInt, Attribute, Const, Contains, Dim, Error, OpId, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, arm_sme, arm_sve, memref, scf, vector};
use moremath::Executor;

use super::_arm_sme::{index, is_tile, loop_over_tile_slices, slice_type, TileLoopRegistry};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The ops the pass looks at or makes
pub(super) trait VectorToSmeRegistry<'a>: TileLoopRegistry<'a> + Rewrites<'a> + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::LoadOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::TransposeOp<'a>> + Contains<vector::OuterProductOp<'a>> + Contains<vector::MaskOp<'a>> + Contains<vector::CreateMaskOp<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>> + Contains<vector::PrintOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<arm_sme::TileLoadOp<'a>> + Contains<arm_sme::TileStoreOp<'a>> + Contains<arm_sme::GetTileOp<'a>> + Contains<arm_sme::InsertTileSliceOp<'a>> + Contains<arm_sme::ExtractTileSliceOp<'a>> + Contains<arm_sme::StoreTileSliceOp<'a>> + Contains<arm_sme::OuterProductOp<'a>> + Contains<arm_sve::PselOp<'a>> {}

impl<'a, O> VectorToSmeRegistry<'a> for O where O: TileLoopRegistry<'a> + Rewrites<'a> + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::LoadOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::TransposeOp<'a>> + Contains<vector::OuterProductOp<'a>> + Contains<vector::MaskOp<'a>> + Contains<vector::CreateMaskOp<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>> + Contains<vector::PrintOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<arm_sme::TileLoadOp<'a>> + Contains<arm_sme::TileStoreOp<'a>> + Contains<arm_sme::GetTileOp<'a>> + Contains<arm_sme::InsertTileSliceOp<'a>> + Contains<arm_sme::ExtractTileSliceOp<'a>> + Contains<arm_sme::StoreTileSliceOp<'a>> + Contains<arm_sme::OuterProductOp<'a>> + Contains<arm_sve::PselOp<'a>> {}

fn ty<'a, O: VectorToSmeRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, v: ValueId) -> Type<'a> {
    rw.ssa().value_type(v).clone()
}

fn is_memref(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == ShapedKind::MemRef)
}

fn vertical<'a>() -> Option<Attribute<'a>> {
    Some(Attribute::dialect("arm_sme.layout", "<vertical>"))
}

/// The permutation map's layout: `None` when it is not a permutation, else whether it transposes
fn layout_of(map: &Attribute<'_>) -> Option<bool> {
    let m = AffineMap::try_from(map).ok()?;
    let mut seen = vec![false; m.dims as usize];
    if m.results.len() != m.dims as usize {
        return None;
    }
    for e in &m.results {
        let AffineExpr::Dim(d) = e else { return None };
        if core::mem::replace(seen.get_mut(*d as usize)?, true) {
            return None;
        }
    }
    Some(m.results.iter().enumerate().any(|(i, e)| *e != AffineExpr::Dim(i as u32)))
}

fn all_in_bounds(a: &Attribute<'_>) -> bool {
    matches!(a, Attribute::Array(xs) if xs.iter().all(|b| matches!(b, Attribute::Bool(true))))
}

fn tile_load<'a, O: VectorToSmeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, result: Type<'a>, base: ValueId, indices: Vec<ValueId>, padding: Option<ValueId>, mask: Option<ValueId>, layout: Option<Attribute<'a>>) -> ValueId {
    let base_ty = ty(rw, base);
    let padding_ty = padding.iter().map(|p| ty(rw, *p)).collect();
    let mask_ty = mask.iter().map(|m| ty(rw, *m)).collect();
    let parts = arm_sme::TileLoadOpParts { base, indices, padding: padding.into_iter().collect(), mask: mask.into_iter().collect(), base_ty, indices_ty: Type::Index, padding_ty, mask_ty, result };
    rw.put(arm_sme::TileLoadOp { layout }, arm_sme::TileLoadOp::state(parts, Vec::new(), None))
}

fn tile_store<'a, O: VectorToSmeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, value: ValueId, base: ValueId, indices: Vec<ValueId>, mask: Option<ValueId>, layout: Option<Attribute<'a>>) {
    let (value_to_store_ty, base_ty) = (ty(rw, value), ty(rw, base));
    let mask_ty = mask.iter().map(|m| ty(rw, *m)).collect();
    let parts = arm_sme::TileStoreOpParts { value_to_store: value, base, indices, mask: mask.into_iter().collect(), value_to_store_ty, base_ty, indices_ty: Type::Index, mask_ty };
    rw.create(arm_sme::TileStoreOp { layout }, arm_sme::TileStoreOp::state(parts, Vec::new(), None));
}

fn extract_slice<'a, O: VectorToSmeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tile: ValueId, i: ValueId) -> ValueId {
    let tile_ty = ty(rw, tile);
    let result = slice_type(&tile_ty);
    let parts = arm_sme::ExtractTileSliceOpParts { tile, tile_slice_index: i, tile_ty, tile_slice_index_ty: Type::Index, result };
    rw.put(arm_sme::ExtractTileSliceOp::default(), arm_sme::ExtractTileSliceOp::state(parts, Vec::new(), None))
}

fn insert_slice<'a, O: VectorToSmeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, slice: ValueId, tile: ValueId, i: ValueId) -> ValueId {
    let (vector_ty, result) = (ty(rw, slice), ty(rw, tile));
    let parts = arm_sme::InsertTileSliceOpParts { vector: slice, tile, tile_slice_index: i, vector_ty, tile_slice_index_ty: Type::Index, result };
    rw.put(arm_sme::InsertTileSliceOp::default(), arm_sme::InsertTileSliceOp::state(parts, Vec::new(), None))
}

fn create_mask<'a, O: VectorToSmeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, size: ValueId, result: Type<'a>) -> ValueId {
    rw.put(vector::CreateMaskOp::default(), vector::CreateMaskOp::state(vector::CreateMaskOpParts { mask_dim_sizes: vec![size], mask_dim_sizes_ty: Type::Index, result }, Vec::new(), None))
}

/// An extract's / insert's position, each entry static (`Ok`) or a value (`getMixedPosition`)
fn position(statics: &Attribute<'_>, dynamic: &[ValueId]) -> Vec<Result<i64, ValueId>> {
    let mut d = dynamic.iter();
    statics.dense_values().unwrap_or_default().into_iter().map(|s| if s == Dim::DYNAMIC { Err(d.next().copied().unwrap_or_default()) } else { Ok(s) }).collect()
}

/// A position entry as a value (`getAsValues`)
fn as_value<'a, O: VectorToSmeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, p: Result<i64, ValueId>) -> ValueId {
    match p {
        Ok(c) => index(rw, c),
        Err(v) => v,
    }
}

/// A `vector.extract` / `vector.insert` position list's parts (statics, values)
fn position_parts<'a>(p: &[Result<i64, ValueId>]) -> (Attribute<'a>, Vec<ValueId>) {
    let statics: Vec<i64> = p.iter().map(|x| x.unwrap_or(Dim::DYNAMIC)).collect();
    let values = p.iter().filter_map(|x| x.err()).collect();
    (Attribute::dense_i64(&statics), values)
}

/// upstream's `TransferReadToArmSMELowering`
pub struct TransferReadToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for TransferReadToArmSme {
    const NAME: &'static str = "TransferReadToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransferReadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(r) = rw.ssa().get::<vector::TransferReadOp<'a>>(op) else { return false };
        let (map, in_bounds) = (r.permutation_map.clone(), r.in_bounds.clone());
        let vt = ty(rw, rw.ssa().results(op)[0]);
        let base = rw.ssa().operand(op, 0);
        if AffineMap::try_from(&map).map_or(true, |m| m.results.len() != 2) || !is_tile(&vt) || !is_memref(&ty(rw, base)) || !all_in_bounds(&in_bounds) {
            return false;
        }
        let Some(transposed) = layout_of(&map) else { return false };
        let indices = rw.ssa().operand_group(op, 1).to_vec();
        let mask = rw.ssa().operand_group(op, 3).first().copied();
        let padding = mask.map(|_| rw.ssa().operand(op, 2));
        rw.set_before(op);
        let l = tile_load(rw, vt, base, indices, padding, mask, if transposed { vertical() } else { None });
        rw.replace_op(op, &[l]);
        true
    }
}

/// upstream's `TransferWriteToArmSMELowering`
pub struct TransferWriteToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for TransferWriteToArmSme {
    const NAME: &'static str = "TransferWriteToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransferWriteOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(w) = rw.ssa().get::<vector::TransferWriteOp<'a>>(op) else { return false };
        let (map, in_bounds) = (w.permutation_map.clone(), w.in_bounds.clone());
        let (value, base) = (rw.ssa().operand(op, 0), rw.ssa().operand(op, 1));
        if !is_tile(&ty(rw, value)) || !is_memref(&ty(rw, base)) || !all_in_bounds(&in_bounds) {
            return false;
        }
        let Some(transposed) = layout_of(&map) else { return false };
        let indices = rw.ssa().operand_group(op, 2).to_vec();
        let mask = rw.ssa().operand_group(op, 3).first().copied();
        rw.set_before(op);
        tile_store(rw, value, base, indices, mask, if transposed { vertical() } else { None });
        rw.erase_op(op);
        true
    }
}

/// upstream's `VectorLoadToArmSMELowering`
pub struct VectorLoadToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for VectorLoadToArmSme {
    const NAME: &'static str = "VectorLoadToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::LoadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let vt = ty(rw, rw.ssa().results(op)[0]);
        if !is_tile(&vt) {
            return false;
        }
        let (base, indices) = (rw.ssa().operand(op, 0), rw.ssa().operand_group(op, 1).to_vec());
        rw.set_before(op);
        let l = tile_load(rw, vt, base, indices, None, None, None);
        rw.replace_op(op, &[l]);
        true
    }
}

/// upstream's `VectorStoreToArmSMELowering`
pub struct VectorStoreToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for VectorStoreToArmSme {
    const NAME: &'static str = "VectorStoreToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::StoreOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let value = rw.ssa().operand(op, 0);
        if !is_tile(&ty(rw, value)) {
            return false;
        }
        let (base, indices) = (rw.ssa().operand(op, 1), rw.ssa().operand_group(op, 2).to_vec());
        rw.set_before(op);
        tile_store(rw, value, base, indices, None, None);
        rw.erase_op(op);
        true
    }
}

/// upstream's `BroadcastOpToArmSMELowering`
pub struct BroadcastToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for BroadcastToArmSme {
    const NAME: &'static str = "BroadcastOpToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::BroadcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tile_ty = ty(rw, rw.ssa().results(op)[0]);
        if !is_tile(&tile_ty) {
            return false;
        }
        let src = rw.ssa().operand(op, 0);
        let src_ty = ty(rw, src);
        let rank = match &src_ty {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => s.shape.as_ref().map_or(0, Vec::len),
            Type::Integer { .. } | Type::Float(_) => 0,
            _ => return false,
        };
        rw.set_before(op);
        let slice = match rank {
            0 => {
                let st = slice_type(&tile_ty);
                rw.put(vector::BroadcastOp::default(), vector::BroadcastOp::state(vector::BroadcastOpParts { source: src, source_ty: src_ty, vector: st }, Vec::new(), None))
            }
            1 => src,
            _ => return false,
        };
        let init = rw.put(arm_sme::GetTileOp::default(), arm_sme::GetTileOp::state(arm_sme::GetTileOpParts { tile: tile_ty }, Vec::new(), None));
        let f = loop_over_tile_slices(rw, op, init, |rw, i, cur| insert_slice(rw, slice, cur, i));
        let r = rw.ssa().results(f)[0];
        rw.replace_op(op, &[r]);
        true
    }
}

/// upstream's `TransposeOpToArmSMELowering`
pub struct TransposeToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for TransposeToArmSme {
    const NAME: &'static str = "TransposeOpToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tile_ty = ty(rw, rw.ssa().results(op)[0]);
        if !is_tile(&tile_ty) {
            return false;
        }
        let Some(t) = rw.ssa().get::<vector::TransposeOp<'a>>(op) else { return false };
        if t.permutation.dense_values().as_deref() != Some(&[1, 0][..]) {
            return false;
        }
        let input = rw.ssa().operand(op, 0);
        if let Some(x) = rw.ssa().defining_op(input).filter(|d| rw.ssa().is::<vector::TransferReadOp<'a>>(*d))
            && rw.ssa().uses(input).len() == 1
        {
            let map: Attribute<'a> = (&AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(1), AffineExpr::Dim(0)] }).into();
            rw.modify(x, |s| {
                if let Some(r) = s.get_mut::<vector::TransferReadOp<'a>>(x) {
                    r.permutation_map = map;
                }
            });
            rw.replace_op(op, &[input]);
            return true;
        }
        rw.set_before(op);
        let vscale = rw.put(vector::VectorScaleOp::default(), vector::VectorScaleOp::state(vector::VectorScaleOpParts { res: Type::Index }, Vec::new(), None));
        let rows = tile_ty.dims().and_then(|d| d.first().copied()).unwrap_or(1);
        let min = index(rw, rows);
        let c0 = index(rw, 0);
        let n = rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: vscale, rhs: min, result: Type::Index }, Vec::new(), None));
        let buf_ty = Type::Shaped(alloc::boxed::Box::new(mlircontext::Shaped { kind: ShapedKind::MemRef, shape: Some(vec![Dim::Dynamic, Dim::Dynamic]), elem: tile_ty.element_type().clone().into(), extras: Vec::new() }));
        let ap = memref::AllocaOpParts { dynamic_sizes: vec![n, n], symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: buf_ty };
        let buf = rw.put(memref::AllocaOp::default(), memref::AllocaOp::state(ap, Vec::new(), None));
        tile_store(rw, input, buf, vec![c0, c0], None, None);
        let l = tile_load(rw, tile_ty, buf, vec![c0, c0], None, None, vertical());
        rw.replace_op(op, &[l]);
        true
    }
}

/// upstream's `VectorOuterProductToArmSMELowering`
pub struct OuterProductToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for OuterProductToArmSme {
    const NAME: &'static str = "VectorOuterProductToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::OuterProductOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(o) = rw.ssa().get::<vector::OuterProductOp<'a>>(op) else { return false };
        if o.kind.as_ref().is_some_and(|k| !format!("{k}").contains("add")) {
            return false;
        }
        let (lhs, rhs) = (rw.ssa().operand(op, 0), rw.ssa().operand(op, 1));
        let acc = rw.ssa().operand_group(op, 2).to_vec();
        let result = ty(rw, rw.ssa().results(op)[0]);
        if !matches!(ty(rw, rhs), Type::Shaped(_)) || !is_tile(&result) {
            return false;
        }
        let mut root = op;
        let (mut lm, mut rm) = (Vec::new(), Vec::new());
        if let Some(mask_op) = rw.ssa().parent_op(op).filter(|p| rw.ssa().is::<vector::MaskOp<'a>>(*p)) {
            let mask = rw.ssa().operand(mask_op, 0);
            let Some(cm) = rw.ssa().defining_op(mask).filter(|d| rw.ssa().is::<vector::CreateMaskOp<'a>>(*d)) else { return false };
            let sizes = rw.ssa().operands(cm).to_vec();
            let mask_ty = ty(rw, mask);
            let operand_mask_ty = slice_type(&mask_ty);
            rw.set_before(mask_op);
            lm = vec![create_mask(rw, sizes[0], operand_mask_ty.clone())];
            rm = vec![create_mask(rw, sizes[1], operand_mask_ty)];
            root = mask_op;
        }
        rw.set_before(root);
        let lhs_ty = ty(rw, lhs);
        let mask_tys: Vec<Type<'a>> = lm.iter().map(|m| ty(rw, *m)).collect();
        let acc_ty = acc.iter().map(|a| ty(rw, *a)).collect();
        let parts = arm_sme::OuterProductOpParts { lhs, rhs, lhs_mask: lm, rhs_mask: rm, acc, lhs_ty, lhs_mask_ty: mask_tys.clone(), rhs_mask_ty: mask_tys, acc_ty, result };
        let r = rw.put(arm_sme::OuterProductOp::default(), arm_sme::OuterProductOp::state(parts, Vec::new(), None));
        rw.replace_op(root, &[r]);
        true
    }
}

/// upstream's `VectorExtractToArmSMELowering`
pub struct ExtractToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for ExtractToArmSme {
    const NAME: &'static str = "VectorExtractToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let src = rw.ssa().operand(op, 0);
        if !is_tile(&ty(rw, src)) {
            return false;
        }
        let Some(e) = rw.ssa().get::<vector::ExtractOp<'a>>(op) else { return false };
        let statics = e.static_position.clone();
        let dynamic = rw.ssa().operand_group(op, 1).to_vec();
        let pos = position(&statics, &dynamic);
        if pos.is_empty() {
            rw.replace_op(op, &[src]);
            return true;
        }
        rw.set_before(op);
        let i = as_value(rw, pos[0]);
        let slice = extract_slice(rw, src, i);
        if pos.len() == 1 {
            rw.replace_op(op, &[slice]);
            return true;
        }
        let (static_position, dynamic_position) = position_parts(&pos[1..]);
        let (source_ty, result) = (ty(rw, slice), ty(rw, rw.ssa().results(op)[0]));
        let parts = vector::ExtractOpParts { source: slice, dynamic_position, source_ty, dynamic_position_ty: Type::Index, result };
        let r = rw.put(vector::ExtractOp { static_position }, vector::ExtractOp::state(parts, Vec::new(), None));
        rw.replace_op(op, &[r]);
        true
    }
}

/// upstream's `VectorInsertToArmSMELowering`
pub struct InsertToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for InsertToArmSme {
    const NAME: &'static str = "VectorInsertToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::InsertOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if !is_tile(&ty(rw, rw.ssa().results(op)[0])) {
            return false;
        }
        let Some(ins) = rw.ssa().get::<vector::InsertOp<'a>>(op) else { return false };
        let statics = ins.static_position.clone();
        let (source, dest) = (rw.ssa().operand(op, 0), rw.ssa().operand(op, 1));
        let dynamic = rw.ssa().operand_group(op, 2).to_vec();
        let pos = position(&statics, &dynamic);
        if pos.is_empty() {
            rw.replace_op(op, &[source]);
            return true;
        }
        rw.set_before(op);
        let i = as_value(rw, pos[0]);
        let mut slice = source;
        if pos.len() == 2 {
            let cur = extract_slice(rw, dest, i);
            let (static_position, dynamic_position) = position_parts(&pos[1..]);
            let (value_to_store_ty, result) = (ty(rw, source), ty(rw, cur));
            let parts = vector::InsertOpParts { value_to_store: source, dest: cur, dynamic_position, value_to_store_ty, dynamic_position_ty: Type::Index, result };
            slice = rw.put(vector::InsertOp { static_position }, vector::InsertOp::state(parts, Vec::new(), None));
        }
        let r = insert_slice(rw, slice, dest, i);
        rw.replace_op(op, &[r]);
        true
    }
}

/// upstream's `VectorPrintToArmSMELowering`
pub struct PrintToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for PrintToArmSme {
    const NAME: &'static str = "VectorPrintToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::PrintOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(&src) = rw.ssa().operand_group(op, 0).first() else { return false };
        let vt = ty(rw, src);
        if !is_tile(&vt) {
            return false;
        }
        let Some(p) = rw.ssa().get::<vector::PrintOp<'a>>(op) else { return false };
        let punctuation = p.punctuation.clone();
        rw.set_before(op);
        let vscale = rw.put(vector::VectorScaleOp::default(), vector::VectorScaleOp::state(vector::VectorScaleOpParts { res: Type::Index }, Vec::new(), None));
        let rows = vt.dims().and_then(|d| d.first().copied()).unwrap_or(1);
        let min = index(rw, rows);
        let lb = index(rw, 0);
        let ub = rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: min, rhs: vscale, result: Type::Index }, Vec::new(), None));
        let step = index(rw, 1);
        let region = rw.modify(op, |s| s.create_region());
        let fp = scf::ForParts { lower_bound: lb, upper_bound: ub, step, init_args: Vec::new(), region, lower_bound_ty: Type::Index, results: Vec::new() };
        rw.create(scf::For::default(), scf::For::state(fp, Vec::new(), None));
        let b = rw.create_block(region, &[Type::Index]);
        let iv = rw.ssa().args(b)[0];
        rw.set_end(b);
        let slice = extract_slice(rw, src, iv);
        let st = ty(rw, slice);
        rw.create(vector::PrintOp { punctuation, ..Default::default() }, vector::PrintOp::state(vector::PrintOpParts { source: vec![slice], source_ty: vec![st] }, Vec::new(), None));
        rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: Vec::new(), results_ty: Vec::new() }, Vec::new(), None));
        rw.erase_op(op);
        true
    }
}

/// upstream's `FoldTransferWriteOfExtractTileSlice`
pub struct FoldTransferWriteOfExtractTileSlice;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for FoldTransferWriteOfExtractTileSlice {
    const NAME: &'static str = "FoldTransferWriteOfExtractTileSlice";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransferWriteOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(w) = rw.ssa().get::<vector::TransferWriteOp<'a>>(op) else { return false };
        let (map, in_bounds) = (w.permutation_map.clone(), w.in_bounds.clone());
        let (value, base) = (rw.ssa().operand(op, 0), rw.ssa().operand(op, 1));
        if !is_memref(&ty(rw, base)) || !all_in_bounds(&in_bounds) {
            return false;
        }
        let Some(ex) = rw.ssa().defining_op(value).filter(|d| rw.ssa().is::<arm_sme::ExtractTileSliceOp<'a>>(*d)) else { return false };
        let Ok(m) = AffineMap::try_from(&map) else { return false };
        let k = m.results.len() as u32;
        if m.dims < k || m.results.iter().enumerate().any(|(i, e)| *e != AffineExpr::Dim(m.dims - k + i as u32)) {
            return false;
        }
        let layout = rw.ssa().get::<arm_sme::ExtractTileSliceOp<'a>>(ex).and_then(|e| e.layout.clone());
        let (tile, slice_i) = (rw.ssa().operand(ex, 0), rw.ssa().operand(ex, 1));
        let indices = rw.ssa().operand_group(op, 2).to_vec();
        rw.set_before(op);
        let mask = match rw.ssa().operand_group(op, 3).first() {
            Some(m) => *m,
            None => {
                let Type::Shaped(s) = ty(rw, value) else { return false };
                let mut s = s;
                s.elem = Type::I1.into();
                let mt = Type::Shaped(s);
                let value = Const::splat(Scalar::Int(ApInt::new(1, 1)), mt.clone()).into();
                rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: mt }, Vec::new(), None))
            }
        };
        let (tile_ty, mask_ty, base_ty) = (ty(rw, tile), ty(rw, mask), ty(rw, base));
        let parts = arm_sme::StoreTileSliceOpParts { tile, tile_slice_index: slice_i, mask, base, indices, tile_ty, tile_slice_index_ty: Type::Index, mask_ty, base_ty, indices_ty: Type::Index };
        rw.create(arm_sme::StoreTileSliceOp { layout }, arm_sme::StoreTileSliceOp::state(parts, Vec::new(), None));
        rw.erase_op(op);
        true
    }
}

/// upstream's `ExtractFromCreateMaskToPselLowering`
pub struct ExtractFromCreateMaskToPsel;

impl<'a, O: VectorToSmeRegistry<'a>> Pattern<'a, O> for ExtractFromCreateMaskToPsel {
    const NAME: &'static str = "ExtractFromCreateMaskToPselLowering";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(e) = rw.ssa().get::<vector::ExtractOp<'a>>(op) else { return false };
        let statics = e.static_position.clone();
        let dynamic = rw.ssa().operand_group(op, 1).to_vec();
        let pos = position(&statics, &dynamic);
        let result = ty(rw, rw.ssa().results(op)[0]);
        if pos.len() != 1 || !matches!(&result, Type::Shaped(s) if s.kind == ShapedKind::Vector) {
            return false;
        }
        let src = rw.ssa().operand(op, 0);
        let Some(cm) = rw.ssa().defining_op(src).filter(|d| rw.ssa().is::<vector::CreateMaskOp<'a>>(*d)) else { return false };
        let mask_ty = ty(rw, src);
        let Type::Shaped(ms) = &mask_ty else { return false };
        let Some(shape) = ms.shape.clone() else { return false };
        let sve = |d: &Dim| matches!(d, Dim::Scalable(n) if *n > 0 && *n <= 16 && (*n as u32).is_power_of_two());
        if shape.len() != 2 || !shape.iter().all(sve) {
            return false;
        }
        let sizes = rw.ssa().operands(cm).to_vec();
        let mut row_ty = ms.clone();
        row_ty.shape = Some(vec![shape[0]]);
        let mut col_ty = ms.clone();
        col_ty.shape = Some(vec![shape[1]]);
        rw.set_before(cm);
        let row = create_mask(rw, sizes[0], Type::Shaped(row_ty));
        let col = create_mask(rw, sizes[1], Type::Shaped(col_ty));
        rw.set_before(op);
        let i = as_value(rw, pos[0]);
        let p2_ty = ty(rw, row);
        let parts = arm_sve::PselOpParts { p1: col, p2: row, index: i, p2_ty, index_ty: Type::Index, result };
        let r = rw.put(arm_sve::PselOp::default(), arm_sve::PselOp::state(parts, Vec::new(), None));
        rw.replace_op(op, &[r]);
        true
    }
}

type VectorToSmePatterns = (BroadcastToArmSme, (TransferReadToArmSme, (TransferWriteToArmSme, (TransposeToArmSme, (VectorLoadToArmSme, (VectorStoreToArmSme, (OuterProductToArmSme, (ExtractToArmSme, (InsertToArmSme, (PrintToArmSme, (FoldTransferWriteOfExtractTileSlice, (ExtractFromCreateMaskToPsel, ()))))))))))));

/// `convert-vector-to-arm-sme`
pub struct ConvertVectorToArmSme;

impl<'a, O: VectorToSmeRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertVectorToArmSme {
    const NAME: &'static str = "convert-vector-to-arm-sme";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, VectorToSmePatterns> = Selection::all();
        // upstream ignores whether the rewrite converged
        let _ = apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default());
        Ok(())
    }
}
