use alloc::vec;

use alloc::boxed::Box;
use mlirformat::{gpu_hand, Attribute, Op, Type};

use crate::Dimension;
use crate::{ConversionRewriter, LlvmOptions, OpId, ValueId};
use crate::prelude::*;
use mlirformat::llvm;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexKind {
    Other,
    Block,
    Grid,
    Cluster,
}

impl IndexKind {
    /// The discardable attribute a function other than `gpu.func` carries the launch size in
    const fn known(self) -> Option<&'static str> {
        match self {
            IndexKind::Block => Some("gpu.known_block_size"),
            IndexKind::Grid => Some("gpu.known_grid_size"),
            IndexKind::Cluster => Some("gpu.known_cluster_size"),
            IndexKind::Other => None,
        }
    }
}

pub fn constant_range<'a>(lo: i64, hi: i64) -> Attribute<'a> {
    Attribute::dialect_with("llvm.constant_range", format_args!("i32, {lo}, {hi}"))
}

/// An index intrinsic along one axis, made with its `range`
pub type MakeIndex = for<'a> fn(Option<Attribute<'a>>) -> Box<dyn Op<'a> + 'a>;

/// How a gpu index op lowers: its intrinsic along x, y and z, the launch size it is bounded by and
/// whether it is a size (its range from 1) or an id (from 0)
pub struct IndexLowering {
    pub axes: [MakeIndex; 3],
    pub kind: IndexKind,
    pub dim: bool,
}

/// The [`MakeIndex`]es of the i32 index intrinsic structs `$x`, `$y`, `$z`
#[macro_export]
macro_rules! index_axes {
    ($($op:ident)::+, $($y:ident)::+, $($z:ident)::+) => {
        [
            |range| alloc::boxed::Box::new($($op)::+ { range, res: mlirformat::Type::int(32), ..Default::default() }),
            |range| alloc::boxed::Box::new($($y)::+ { range, res: mlirformat::Type::int(32), ..Default::default() }),
            |range| alloc::boxed::Box::new($($z)::+ { range, res: mlirformat::Type::int(32), ..Default::default() }),
        ]
    };
}

/// Building gpu index ops' llvm forms with a conversion rewriter.
pub trait GpuIndexBuild<'a> {
    fn fit_index(&mut self, v: ValueId, o: LlvmOptions) -> ValueId;
    fn known_bound(&self, op: OpId, kind: IndexKind, d: Dimension) -> Option<i64>;
    /// Lowers the index op `op` along `dimension`, at most `upper_bound`
    fn gpu_index(&mut self, op: OpId, o: LlvmOptions, how: &IndexLowering, dimension: &Attribute<'a>, upper_bound: Option<&Attribute<'a>>) -> bool;
}

impl<'a> GpuIndexBuild<'a> for ConversionRewriter<'_, 'a, '_> {
    fn fit_index(&mut self, v: ValueId, o: LlvmOptions) -> ValueId {
        match o.index_bitwidth {
            32 => v,
            w if w > 32 => self.emit(llvm::SExtOp { arg: v, arg_ty: self.ty(v), res: Type::int(w), ..Default::default() }),
            w => self.emit(llvm::TruncOp { arg: v, arg_ty: self.ty(v), res: Type::int(w), ..Default::default() }),
        }
    }

    fn known_bound(&self, op: OpId, kind: IndexKind, d: Dimension) -> Option<i64> {
        let attr = kind.known()?;
        let f = self.parent_function(op)?;
        let b = &*self.rw.body;
        let a = match b[f].typed::<gpu_hand::Func>() {
            Some(func) => match kind {
                IndexKind::Block => func.known_block_size.clone(),
                IndexKind::Grid => func.known_grid_size.clone(),
                IndexKind::Cluster => func.known_cluster_size.clone(),
                IndexKind::Other => None,
            },
            // another function carries it as a discardable attribute
            None => b[f].get(attr),
        }?;
        a.dense_values()?.get(d as usize).copied()
    }

    fn gpu_index(&mut self, op: OpId, o: LlvmOptions, how: &IndexLowering, dimension: &Attribute<'a>, upper_bound: Option<&Attribute<'a>>) -> bool {
        let Ok(d) = Dimension::try_from(dimension) else { return false };
        let known = self.known_bound(op, how.kind, d);
        let dim = i64::from(how.dim);
        let range = match known {
            Some(k) if how.dim && k < i64::from(u32::MAX) => Some(constant_range(k, k + 1)),
            _ => {
                let bound = match upper_bound {
                    Some(Attribute::Int { lit, .. }) => lit.parse().ok(),
                    _ => known,
                };
                bound.map(|ub| constant_range(dim, (ub + dim).min(i64::from(u32::MAX))))
            }
        };
        self.rw.set_before(op);
        let r = self.emit_box((how.axes[d as usize])(range));
        let r = self.fit_index(r, o);
        self.replace(op, vec![vec![r]]);
        true
    }
}
