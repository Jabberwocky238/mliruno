//! What mpi's canonicalization patterns share (upstream `MPIOps.cpp`): a rank or size of the world
//! communicator that a `dlti.map` around it gives becomes a constant; a buffer that is a
//! `memref.cast` of a static shape to a dynamic one is the cast's source

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Registry, Type, ValueId, SSA};
use mlirformat::{arith, memref, mpi};

use crate::rewrite::Rewriter;

pub(super) const WORLD_RANK: &str = "MPI:comm_world_rank";
pub(super) const WORLD_SIZE: &str = "MPI:comm_world_size";

/// What mpi's patterns ask of a registry: the world communicator, the constants they make, the
/// casts they look through
pub(super) trait MpiRegistry<'a>: Registry + Contains<mpi::CommWorldOp<'a>> + Contains<arith::Constant<'a>> + Contains<memref::CastOp<'a>> {}

impl<'a, O: Registry + Contains<mpi::CommWorldOp<'a>> + Contains<arith::Constant<'a>> + Contains<memref::CastOp<'a>>> MpiRegistry<'a> for O {}

fn def_of<O: Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The value of `key` in the nearest `dlti.map` attribute of an op around `op`
fn dlti<O: Registry>(ssa: &SSA<'_, O>, op: OpId, key: &str) -> Option<i64> {
    let quoted = alloc::format!("\"{key}\"");
    for p in ssa.ancestors(op) {
        if p == op {
            continue;
        }
        for a in ssa.attrs(p) {
            let Some(Attribute::Extended { ext, .. }) = &a.value else { continue };
            if ext.name != "dlti.map" {
                continue;
            }
            let body = ext.body.as_deref().unwrap_or("").trim_start_matches('<').trim_end_matches('>');
            for entry in body.split(',') {
                let Some((k, v)) = entry.split_once('=') else { continue };
                if k.trim() == quoted {
                    return v.split(':').next()?.trim().parse().ok();
                }
            }
        }
    }
    None
}

/// `op` (a rank or a size of the world communicator) replaced by the `i32` constant of `key`
pub(super) fn fold_to_dlti<'a, O: MpiRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, key: &str) -> bool {
    let b = rw.ssa();
    if def_of::<O, mpi::CommWorldOp<'a>>(b, b.operand(op, 0)).is_none() || b.results(op).len() != 1 {
        return false;
    }
    let Some(v) = dlti(b, op, key) else { return false };
    let i32 = Type::int(32);
    rw.set_before(op);
    let state = arith::Constant::state(arith::ConstantParts { result: i32.clone() }, Vec::new(), None);
    let r = rw.put(arith::Constant { value: Attribute::of_int(v.into(), i32) }, state);
    rw.replace_op(op, &[r]);
    true
}

/// The buffer of `op` (its operand 0), a `memref.cast` of a static shape to a dynamic one, taken
/// from before the cast
pub(super) fn fold_cast<'a, O: MpiRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let static_shape = |v: ValueId| b.value_type(v).dims().is_some_and(|d| !d.contains(&mlircontext::Dim::DYNAMIC));
    let buf = b.operand(op, 0);
    if static_shape(buf) {
        return false;
    }
    let Some(cast) = def_of::<O, memref::CastOp<'a>>(b, buf) else { return false };
    let src = b.operand(cast, 0);
    if !static_shape(src) {
        return false;
    }
    rw.set_operand(op, 0, src);
    true
}
