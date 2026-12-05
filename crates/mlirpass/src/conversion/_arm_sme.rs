//! What the ArmSME conversions share (upstream `ArmSME/IR/Utils.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Dim, FloatKind, OpId, Signedness, Type, ValueId};
use mlirformat::{arith, scf, vector};

use crate::rewrite::Rewriter;

/// upstream's `MinStreamingVectorLengthInBits`
const MIN_STREAMING_VECTOR_BITS: u32 = 128;

/// upstream's `isValidSMETileElementType`
pub(super) fn tile_element_ok(t: &Type<'_>) -> bool {
    match t {
        Type::Integer { signedness: Signedness::Signless, width } => matches!(width, 8 | 16 | 32 | 64 | 128),
        Type::Float(k) => matches!(k, FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64 | FloatKind::F128),
        _ => false,
    }
}

/// upstream's `getSMETileSliceMinNumElts`
pub(super) fn slice_min_elts(t: &Type<'_>) -> i64 {
    (MIN_STREAMING_VECTOR_BITS / t.bit_width().unwrap_or(MIN_STREAMING_VECTOR_BITS)) as i64
}

/// upstream's `isValidSMETileVectorType`: `vector<[N]x[N]xT>`, N the elements of a minimal slice
pub(super) fn is_tile(ty: &Type<'_>) -> bool {
    let Type::Shaped(s) = ty else { return false };
    let Some(shape) = &s.shape else { return false };
    if !tile_element_ok(&s.elem) {
        return false;
    }
    let n = slice_min_elts(&s.elem);
    shape.len() == 2 && shape.iter().all(|d| *d == Dim::Scalable(n))
}

/// The 1-d type of one slice of tile type `ty` (its first dimension dropped)
pub(super) fn slice_type<'a>(ty: &Type<'a>) -> Type<'a> {
    let Type::Shaped(s) = ty else { return ty.clone() };
    let mut s = s.clone();
    if let Some(shape) = &mut s.shape {
        shape.remove(0);
    }
    Type::Shaped(s)
}

/// What the loop over tile slices makes
pub(super) trait TileLoopRegistry<'a>: mlirformat::Registry<'a> + Contains<arith::Constant<'a>> + Contains<arith::MulI<'a>> + Contains<vector::VectorScaleOp<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>> {}

impl<'a, O> TileLoopRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<arith::Constant<'a>> + Contains<arith::MulI<'a>> + Contains<vector::VectorScaleOp<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>> {}

pub(super) fn index<'a, O: TileLoopRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: i64) -> ValueId {
    rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
}

/// upstream's `createLoopOverTileSlices`: `scf.for` over the slices of `init`'s tile (vscale times
/// its first dimension) carrying the tile, `body` (slice index, current tile) giving the next one;
/// made at the insertion point, which is after the loop when done. The loop's op
pub(super) fn loop_over_tile_slices<'a, O: TileLoopRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId, init: ValueId, body: impl FnOnce(&mut Rewriter<'_, 'a, O>, ValueId, ValueId) -> ValueId) -> OpId {
    let tile_ty = rw.ssa().value_type(init).clone();
    let rows = tile_ty.dims().and_then(|d| d.first().copied()).unwrap_or(1);
    let step = index(rw, 1);
    let min = index(rw, rows);
    let vscale = rw.put(vector::VectorScaleOp::default(), vector::VectorScaleOp::state(vector::VectorScaleOpParts { res: Type::Index }, Vec::new(), None));
    let lb = index(rw, 0);
    let ub = rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: min, rhs: vscale, result: Type::Index }, Vec::new(), None));
    let region = rw.modify(anchor, |s| s.create_region());
    let parts = scf::ForParts { lower_bound: lb, upper_bound: ub, step, init_args: vec![init], region, lower_bound_ty: Type::Index, results: vec![tile_ty.clone()] };
    let op = rw.create(scf::For::default(), scf::For::state(parts, Vec::new(), None));
    let b = rw.create_block(region, &[Type::Index, tile_ty.clone()]);
    let args = rw.ssa().args(b).to_vec();
    rw.set_end(b);
    let next = body(rw, args[0], args[1]);
    rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vec![next], results_ty: vec![tile_ty] }, Vec::new(), None));
    rw.set_after(op);
    op
}
