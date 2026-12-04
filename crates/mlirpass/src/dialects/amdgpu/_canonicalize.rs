//! What amdgpu's canonicalization patterns share (upstream `AMDGPUDialect.cpp`): the addressing of
//! raw buffer ops, whether it is statically out of bounds, the zero of a type

use alloc::vec::Vec;
use mlircontext::{ApFloat, ApInt, Attribute, Const, Contains, Dim, OpId, Registry, Scalar, Type, ValueId, SSA};
use mlirformat::{amdgpu, arith};

use crate::analysis::MemrefLayout;

pub(super) const PACKED_SCALES: i64 = 4;

/// What amdgpu's patterns ask of a registry: the constants they read and make
pub(super) trait AmdgpuRegistry<'a>: Registry + Contains<arith::Constant<'a>> {}

impl<'a, O: Registry + Contains<arith::Constant<'a>>> AmdgpuRegistry<'a> for O {}

pub(super) fn def_of<O: Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The value of `v` if an `arith.constant` defines it
pub(super) fn constant_of<'a, O: AmdgpuRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Attribute<'a>> {
    def_of::<O, arith::Constant<'a>>(ssa, v).and_then(|d| ssa.get::<arith::Constant<'a>>(d)).map(|c| c.value.clone())
}

pub(super) fn attr_int(a: &Option<Attribute<'_>>) -> Option<i64> {
    match a.as_ref()? {
        Attribute::Int { lit, .. } => lit.parse().ok(),
        _ => None,
    }
}

/// The addressing of a raw buffer op: its buffer, indices, sgpr offset and bounds settings
pub(super) struct Addressing<'a> {
    memref: ValueId,
    indices: Vec<ValueId>,
    sgpr_offset: Vec<ValueId>,
    bounds_check: Option<Attribute<'a>>,
    index_offset: Option<Attribute<'a>>,
}

/// A raw buffer op: its addressing
pub(super) trait RawBuffer<'a> {
    fn addressing<O: Registry>(&self, ssa: &SSA<'a, O>, op: OpId) -> Addressing<'a>;
}

impl<'a> RawBuffer<'a> for amdgpu::RawBufferLoadOp<'a> {
    fn addressing<O: Registry>(&self, ssa: &SSA<'a, O>, op: OpId) -> Addressing<'a> {
        Addressing { memref: Self::memref(ssa, op), indices: Self::indices(ssa, op).to_vec(), sgpr_offset: Self::sgpr_offset(ssa, op).to_vec(), bounds_check: self.bounds_check.clone(), index_offset: self.index_offset.clone() }
    }
}

impl<'a> RawBuffer<'a> for amdgpu::RawBufferStoreOp<'a> {
    fn addressing<O: Registry>(&self, ssa: &SSA<'a, O>, op: OpId) -> Addressing<'a> {
        Addressing { memref: Self::memref(ssa, op), indices: Self::indices(ssa, op).to_vec(), sgpr_offset: Self::sgpr_offset(ssa, op).to_vec(), bounds_check: self.bounds_check.clone(), index_offset: self.index_offset.clone() }
    }
}

impl<'a> RawBuffer<'a> for amdgpu::RawBufferAtomicFaddOp<'a> {
    fn addressing<O: Registry>(&self, ssa: &SSA<'a, O>, op: OpId) -> Addressing<'a> {
        Addressing { memref: Self::memref(ssa, op), indices: Self::indices(ssa, op).to_vec(), sgpr_offset: Self::sgpr_offset(ssa, op).to_vec(), bounds_check: self.bounds_check.clone(), index_offset: self.index_offset.clone() }
    }
}

impl<'a> RawBuffer<'a> for amdgpu::RawBufferAtomicFmaxOp<'a> {
    fn addressing<O: Registry>(&self, ssa: &SSA<'a, O>, op: OpId) -> Addressing<'a> {
        Addressing { memref: Self::memref(ssa, op), indices: Self::indices(ssa, op).to_vec(), sgpr_offset: Self::sgpr_offset(ssa, op).to_vec(), bounds_check: self.bounds_check.clone(), index_offset: self.index_offset.clone() }
    }
}

impl<'a> RawBuffer<'a> for amdgpu::RawBufferAtomicSmaxOp<'a> {
    fn addressing<O: Registry>(&self, ssa: &SSA<'a, O>, op: OpId) -> Addressing<'a> {
        Addressing { memref: Self::memref(ssa, op), indices: Self::indices(ssa, op).to_vec(), sgpr_offset: Self::sgpr_offset(ssa, op).to_vec(), bounds_check: self.bounds_check.clone(), index_offset: self.index_offset.clone() }
    }
}

impl<'a> RawBuffer<'a> for amdgpu::RawBufferAtomicUminOp<'a> {
    fn addressing<O: Registry>(&self, ssa: &SSA<'a, O>, op: OpId) -> Addressing<'a> {
        Addressing { memref: Self::memref(ssa, op), indices: Self::indices(ssa, op).to_vec(), sgpr_offset: Self::sgpr_offset(ssa, op).to_vec(), bounds_check: self.bounds_check.clone(), index_offset: self.index_offset.clone() }
    }
}

impl<'a> RawBuffer<'a> for amdgpu::RawBufferAtomicCmpswapOp<'a> {
    fn addressing<O: Registry>(&self, ssa: &SSA<'a, O>, op: OpId) -> Addressing<'a> {
        Addressing { memref: Self::memref(ssa, op), indices: Self::indices(ssa, op).to_vec(), sgpr_offset: Self::sgpr_offset(ssa, op).to_vec(), bounds_check: self.bounds_check.clone(), index_offset: self.index_offset.clone() }
    }
}

/// The value of `v`, an `i32` constant, unsigned
fn const_u32<'a, O: AmdgpuRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i64> {
    if *ssa.value_type(v) != Type::int(32) {
        return None;
    }
    Some(Const::try_from(&constant_of(ssa, v)?).ok()?.as_int()?.unsigned() as i64)
}

/// Whether the access of `r` is past the end of its static buffer, bounds checked
pub(super) fn out_of_bounds<'a, O: AmdgpuRegistry<'a>>(ssa: &SSA<'a, O>, r: &Addressing<'a>) -> bool {
    if matches!(r.bounds_check, Some(Attribute::Bool(false))) {
        return false;
    }
    let Type::Shaped(s) = ssa.value_type(r.memref) else { return false };
    let Some(shape) = s.shape.as_ref().filter(|d| d.iter().all(|d| matches!(d, Dim::Static(_)))) else { return false };
    let Some((strides, offset)) = s.strides_and_offset() else { return false };
    let mut result = offset + attr_int(&r.index_offset).unwrap_or(0);
    if let Some(&sgpr) = r.sgpr_offset.first() {
        let Some(v) = const_u32(ssa, sgpr) else { return false };
        result += v;
    }
    if strides.len() != r.indices.len() {
        return false;
    }
    for (stride, idx) in strides.iter().zip(&r.indices) {
        let Some(v) = const_u32(ssa, *idx) else { return false };
        result += stride * v;
    }
    if result > i64::from(u32::MAX) {
        return false;
    }
    let elements: i64 = shape.iter().map(|d| if let Dim::Static(n) = d { *n } else { 0 }).product();
    result >= elements
}

/// The zero of type `ty` (a splat of a shaped one)
pub(super) fn zero<'a>(ty: &Type<'a>) -> Option<Attribute<'a>> {
    let elem = ty.element_type();
    let s = match elem {
        Type::Float(k) => Scalar::Float(ApFloat::from_f64(*k, 0.0)?),
        t => Scalar::Int(ApInt::zero(t.int_width()?.0)),
    };
    Some(if matches!(ty, Type::Shaped(_)) { Const::splat(s, ty.clone()).into() } else { Const::scalar(s, ty.clone()).into() })
}
