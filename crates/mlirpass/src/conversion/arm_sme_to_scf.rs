//! `convert-arm-sme-to-scf` (upstream `ArmSMEToSCF.cpp`): `arm_sme.tile_load` /
//! `arm_sme.tile_store` made loops over the tile's slices loading / storing one slice each, a
//! `vector.create_mask` mask bounding the rows and masking the columns; a masked load with a
//! padding other than zero made masked 1-d loads inserted slice by slice

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, Const, Contains, Error, OpId, Scalar, Type, ValueId, SSA};
use mlirformat::arith::CmpIPredicate;
use mlirformat::{arith, arm_sme, scf, vector};
use moremath::Executor;

use super::_arm_sme::{index, slice_min_elts, slice_type, TileLoopRegistry};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the pass looks at or makes
pub(super) trait SmeToScfRegistry<'a>: TileLoopRegistry<'a> + Contains<arm_sme::TileLoadOp<'a>> + Contains<arm_sme::TileStoreOp<'a>> + Contains<arm_sme::LoadTileSliceOp<'a>> + Contains<arm_sme::StoreTileSliceOp<'a>> + Contains<arm_sme::InsertTileSliceOp<'a>> + Contains<arm_sme::ZeroOp<'a>> + Contains<arm_sme::GetTileOp<'a>> + Contains<vector::CreateMaskOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::MaskedLoadOp<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::IndexCastUI<'a>> + Contains<arith::MinSI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::CmpI<'a>> {}

impl<'a, O> SmeToScfRegistry<'a> for O where O: TileLoopRegistry<'a> + Contains<arm_sme::TileLoadOp<'a>> + Contains<arm_sme::TileStoreOp<'a>> + Contains<arm_sme::LoadTileSliceOp<'a>> + Contains<arm_sme::StoreTileSliceOp<'a>> + Contains<arm_sme::InsertTileSliceOp<'a>> + Contains<arm_sme::ZeroOp<'a>> + Contains<arm_sme::GetTileOp<'a>> + Contains<vector::CreateMaskOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::MaskedLoadOp<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::IndexCastUI<'a>> + Contains<arith::MinSI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::CmpI<'a>> {}

/// What builds at the rewriter's insertion point
struct B<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: SmeToScfRegistry<'a>> B<'_, '_, 'a, O> {
    fn index(&mut self, v: i64) -> ValueId {
        index(self.rw, v)
    }

    fn index_cast(&mut self, v: ValueId, out: Type<'a>) -> ValueId {
        let in_ty = self.rw.ssa().value_type(v).clone();
        self.rw.put(arith::IndexCast::default(), arith::IndexCast::state(arith::IndexCastParts { input: v, in_ty, out }, Vec::new(), None))
    }

    fn vscale(&mut self) -> ValueId {
        self.rw.put(vector::VectorScaleOp::default(), vector::VectorScaleOp::state(vector::VectorScaleOpParts { res: Type::Index }, Vec::new(), None))
    }

    fn muli(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.rw.ssa().value_type(lhs).clone();
        self.rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs, rhs, result }, Vec::new(), None))
    }

    fn addi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.rw.ssa().value_type(lhs).clone();
        self.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs, rhs, result }, Vec::new(), None))
    }

    fn create_mask(&mut self, sizes: Vec<ValueId>, result: Type<'a>) -> ValueId {
        self.rw.put(vector::CreateMaskOp::default(), vector::CreateMaskOp::state(vector::CreateMaskOpParts { mask_dim_sizes: sizes, mask_dim_sizes_ty: Type::Index, result }, Vec::new(), None))
    }

    fn tile(&mut self, ty: Type<'a>, zero: bool) -> ValueId {
        if zero {
            self.rw.put(arm_sme::ZeroOp::default(), arm_sme::ZeroOp::state(arm_sme::ZeroOpParts { res: ty }, Vec::new(), None))
        } else {
            self.rw.put(arm_sme::GetTileOp::default(), arm_sme::GetTileOp::state(arm_sme::GetTileOpParts { tile: ty }, Vec::new(), None))
        }
    }

    /// `scf.for lb to ub step 1` carrying `init` (if any), at the insertion point; its op, block
    /// (insertion point at its start) and arguments
    fn for_loop(&mut self, anchor: OpId, ub: ValueId, init: Option<ValueId>) -> (OpId, Vec<ValueId>) {
        let lb = self.index(0);
        let step = self.index(1);
        let results: Vec<Type<'a>> = init.iter().map(|v| self.rw.ssa().value_type(*v).clone()).collect();
        let region = self.rw.modify(anchor, |s| s.create_region());
        let parts = scf::ForParts { lower_bound: lb, upper_bound: ub, step, init_args: init.into_iter().collect(), region, lower_bound_ty: Type::Index, results: results.clone() };
        let op = self.rw.create(scf::For::default(), scf::For::state(parts, Vec::new(), None));
        let mut types = vec![Type::Index];
        types.extend(results);
        let b = self.rw.create_block(region, &types);
        let args = self.rw.ssa().args(b).to_vec();
        self.rw.set_end(b);
        (op, args)
    }

    fn yield_(&mut self, results: Vec<ValueId>) {
        let results_ty = results.iter().map(|v| self.rw.ssa().value_type(*v).clone()).collect();
        self.rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results, results_ty }, Vec::new(), None));
    }
}

/// The mask's `vector.create_mask` sizes (`Some(None)`: no mask; `None`: another kind of mask)
fn mask_sizes<'a, O: SmeToScfRegistry<'a>>(ssa: &SSA<'a, O>, mask: Option<ValueId>) -> Option<Option<Vec<ValueId>>> {
    let Some(m) = mask else { return Some(None) };
    let d = ssa.defining_op(m)?;
    ssa.is::<vector::CreateMaskOp<'a>>(d).then(|| Some(ssa.operands(d).to_vec()))
}

/// The 1-d predicate type of tile type `ty`'s slices
fn predicate_type<'a>(ty: &Type<'a>) -> Type<'a> {
    let cols = ty.dims().and_then(|d| d.get(1).copied()).unwrap_or(1);
    Type::vector(&[cols], &[true], Type::I1)
}

/// upstream's `createLoadStoreForOverTileSlices`: a loop over the tile's slices (as many as the
/// mask's rows, at most) with the slice's memref indices and predicate; `body` (slice index,
/// indices, predicate, current tile) gives the next tile when `init` is given. The loop's op
fn load_store_loop<'a, O: SmeToScfRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, anchor: OpId, tile_ty: &Type<'a>, indices: &[ValueId], mask: Option<Vec<ValueId>>, init: Option<ValueId>, body: impl FnOnce(&mut B<'_, '_, 'a, O>, ValueId, Vec<ValueId>, ValueId, Option<ValueId>) -> Option<ValueId>) -> OpId {
    let min = b.index(slice_min_elts(tile_ty.element_type()));
    let vscale = b.vscale();
    let pred_ty = predicate_type(tile_ty);
    let slices = b.muli(min, vscale);
    let (ub, pred) = match mask {
        Some(sizes) => {
            let rows = b.index_cast(sizes[0], Type::int(64));
            let n = b.index_cast(slices, Type::int(64));
            let m = b.rw.put(arith::MinSI::default(), arith::MinSI::state(arith::MinSIParts { lhs: rows, rhs: n, result: Type::int(64) }, Vec::new(), None));
            let ub = b.index_cast(m, Type::Index);
            (ub, b.create_mask(vec![sizes[1]], pred_ty))
        }
        None => {
            let value = Const::splat(Scalar::Int(ApInt::new(1, 1)), pred_ty.clone()).into();
            (slices, b.rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: pred_ty }, Vec::new(), None)))
        }
    };
    let (op, args) = b.for_loop(anchor, ub, init);
    let i = args[0];
    let row = b.addi(indices[0], i);
    let next = body(b, i, vec![row, indices[1]], pred, args.get(1).copied());
    b.yield_(next.into_iter().collect());
    b.rw.set_after(op);
    op
}

/// Whether `pad` is a constant zero
fn zero_pad<'a, O: SmeToScfRegistry<'a>>(ssa: &SSA<'a, O>, pad: ValueId) -> bool {
    let Some(c) = ssa.defining_op(pad).and_then(|d| ssa.get::<arith::Constant<'a>>(d)) else { return false };
    let Ok(k) = Const::try_from(&c.value) else { return false };
    k.splat_value().is_some_and(|s| s.int().is_some_and(|i| i.is_zero()) || s.float().is_some_and(|f| f.is_zero() && !f.is_negative()))
}

/// upstream's `TileLoadOpConversion`
pub struct TileLoadConversion;

impl<'a, O: SmeToScfRegistry<'a>> Pattern<'a, O> for TileLoadConversion {
    const NAME: &'static str = "TileLoadOpConversion";

    fn matches(op: &O) -> bool {
        Contains::<arm_sme::TileLoadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(load) = rw.ssa().get::<arm_sme::TileLoadOp<'a>>(op) else { return false };
        let layout = load.layout.clone();
        let (base, indices) = (rw.ssa().operand(op, 0), rw.ssa().operand_group(op, 1).to_vec());
        let pad = rw.ssa().operand_group(op, 2).first().copied();
        let mask = rw.ssa().operand_group(op, 3).first().copied();
        let tile_ty = rw.ssa().value_type(rw.ssa().results(op)[0]).clone();
        let Some(sizes) = mask_sizes(rw.ssa(), mask) else { return false };
        if indices.len() != 2 || (sizes.is_some() && !pad.is_some_and(|p| zero_pad(rw.ssa(), p))) {
            return false;
        }
        rw.set_before(op);
        let base_ty = rw.ssa().value_type(base).clone();
        let mut b = B { rw };
        let init = b.tile(tile_ty.clone(), sizes.is_some());
        let for_op = load_store_loop(&mut b, op, &tile_ty, &indices, sizes, Some(init), |b, i, idx, pred, cur| {
            let mask_ty = b.rw.ssa().value_type(pred).clone();
            let parts = arm_sme::LoadTileSliceOpParts { base, mask: pred, tile: cur?, indices: idx, tile_slice_index: i, base_ty: base_ty.clone(), mask_ty, indices_ty: Type::Index, tile_slice_index_ty: Type::Index, result: tile_ty.clone() };
            Some(b.rw.put(arm_sme::LoadTileSliceOp { layout: layout.clone() }, arm_sme::LoadTileSliceOp::state(parts, Vec::new(), None)))
        });
        let r = rw.ssa().results(for_op)[0];
        rw.replace_op(op, &[r]);
        true
    }
}

/// upstream's `TileLoadOpWithMaskAndPadNonZeroConversion`
pub struct TileLoadWithMaskAndPadNonZeroConversion;

impl<'a, O: SmeToScfRegistry<'a>> Pattern<'a, O> for TileLoadWithMaskAndPadNonZeroConversion {
    const NAME: &'static str = "TileLoadOpWithMaskAndPadNonZeroConversion";

    fn matches(op: &O) -> bool {
        Contains::<arm_sme::TileLoadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(load) = rw.ssa().get::<arm_sme::TileLoadOp<'a>>(op) else { return false };
        let layout = load.layout.clone();
        let (base, indices) = (rw.ssa().operand(op, 0), rw.ssa().operand_group(op, 1).to_vec());
        let (Some(&pad), Some(&mask)) = (rw.ssa().operand_group(op, 2).first(), rw.ssa().operand_group(op, 3).first()) else { return false };
        let Some(Some(sizes)) = mask_sizes(rw.ssa(), Some(mask)) else { return false };
        if zero_pad(rw.ssa(), pad) || indices.len() != 2 {
            return false;
        }
        let tile_ty = rw.ssa().value_type(rw.ssa().results(op)[0]).clone();
        let base_ty = rw.ssa().value_type(base).clone();
        let pad_ty = rw.ssa().value_type(pad).clone();
        rw.set_before(op);
        let mut b = B { rw };
        let (rows, cols) = (sizes[0], sizes[1]);
        let cols32 = b.rw.put(arith::IndexCastUI::default(), arith::IndexCastUI::state(arith::IndexCastUIParts { input: cols, in_ty: Type::Index, out: Type::int(32) }, Vec::new(), None));
        let init = b.tile(tile_ty.clone(), false);
        let min = b.index(slice_min_elts(tile_ty.element_type()));
        let vscale = b.vscale();
        let slices = b.muli(min, vscale);
        let (for_op, args) = b.for_loop(op, slices, Some(init));
        let (i, cur) = (args[0], args[1]);
        let active = b.rw.put(arith::CmpI { predicate: CmpIPredicate::slt, ..Default::default() }, arith::CmpI::state(arith::CmpIParts { lhs: i, rhs: rows, ty: Type::Index, result: Type::I1 }, Vec::new(), None));
        let active32 = b.rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input: active, in_ty: Type::I1, out: Type::int(32) }, Vec::new(), None));
        let m = b.rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs: active32, rhs: cols32, result: Type::int(32) }, Vec::new(), None));
        let m_index = b.index_cast(m, Type::Index);
        let pred_ty = predicate_type(&tile_ty);
        let mask1 = b.create_mask(vec![m_index], pred_ty.clone());
        let row = b.addi(indices[0], i);
        let slice_ty = slice_type(&tile_ty);
        let pad1 = b.rw.put(vector::BroadcastOp::default(), vector::BroadcastOp::state(vector::BroadcastOpParts { source: pad, source_ty: pad_ty, vector: slice_ty.clone() }, Vec::new(), None));
        let lp = vector::MaskedLoadOpParts { base, indices: vec![row, indices[1]], mask: mask1, pass_thru: pad1, base_ty, indices_ty: Type::Index, mask_ty: pred_ty, pass_thru_ty: slice_ty.clone(), result: slice_ty.clone() };
        let slice = b.rw.put(vector::MaskedLoadOp::default(), vector::MaskedLoadOp::state(lp, Vec::new(), None));
        let ip = arm_sme::InsertTileSliceOpParts { vector: slice, tile: cur, tile_slice_index: i, vector_ty: slice_ty, tile_slice_index_ty: Type::Index, result: tile_ty };
        let next = b.rw.put(arm_sme::InsertTileSliceOp { layout }, arm_sme::InsertTileSliceOp::state(ip, Vec::new(), None));
        b.yield_(vec![next]);
        rw.set_after(for_op);
        let r = rw.ssa().results(for_op)[0];
        rw.replace_op(op, &[r]);
        true
    }
}

/// upstream's `TileStoreOpConversion`
pub struct TileStoreConversion;

impl<'a, O: SmeToScfRegistry<'a>> Pattern<'a, O> for TileStoreConversion {
    const NAME: &'static str = "TileStoreOpConversion";

    fn matches(op: &O) -> bool {
        Contains::<arm_sme::TileStoreOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(store) = rw.ssa().get::<arm_sme::TileStoreOp<'a>>(op) else { return false };
        let layout = store.layout.clone();
        let (value, base, indices) = (rw.ssa().operand(op, 0), rw.ssa().operand(op, 1), rw.ssa().operand_group(op, 2).to_vec());
        let mask = rw.ssa().operand_group(op, 3).first().copied();
        let Some(sizes) = mask_sizes(rw.ssa(), mask) else { return false };
        if indices.len() != 2 {
            return false;
        }
        let tile_ty = rw.ssa().value_type(value).clone();
        let base_ty = rw.ssa().value_type(base).clone();
        rw.set_before(op);
        let mut b = B { rw };
        load_store_loop(&mut b, op, &tile_ty, &indices, sizes, None, |b, i, idx, pred, _| {
            let mask_ty = b.rw.ssa().value_type(pred).clone();
            let parts = arm_sme::StoreTileSliceOpParts { tile: value, tile_slice_index: i, mask: pred, base, indices: idx, tile_ty: tile_ty.clone(), tile_slice_index_ty: Type::Index, mask_ty, base_ty: base_ty.clone(), indices_ty: Type::Index };
            b.rw.create(arm_sme::StoreTileSliceOp { layout: layout.clone() }, arm_sme::StoreTileSliceOp::state(parts, Vec::new(), None));
            None
        });
        rw.erase_op(op);
        true
    }
}

/// `convert-arm-sme-to-scf`
pub struct ConvertArmSmeToScf;

impl<'a, O: SmeToScfRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertArmSmeToScf {
    const NAME: &'static str = "convert-arm-sme-to-scf";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (TileLoadConversion, (TileLoadWithMaskAndPadNonZeroConversion, (TileStoreConversion, ())))> = Selection::all();
        apply_partial_conversion::<O, _, (), (IsOp<arm_sme::TileLoadOp<'a>>, (IsOp<arm_sme::TileStoreOp<'a>>, ()))>(ssa, op, &patterns).map_err(|e| Error(String::from(e.0.as_str())))
    }
}

