//! `ShapeToShapeLowering`（`shape-to-shape-lowering`）：`shape.num_elements` 改写成 `shape.reduce`——初值 1，
//! 每一维把累积值乘上这一维的长度（上游 `ShapeToShapeLowering.cpp`）。
//!
//! - 初值按结果类型物化（同 `ShapeDialect::materializeConstant`）：`index` 用 `arith.constant`，`!shape.size` 用
//!   `shape.const_size`。
//! - `shape.reduce` 体的块参数同上游 `ReduceOp::build`：维序号（`index`）、维长（形状是 `!shape.shape` 时为
//!   `!shape.size`，否则 `index`）、累积值。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData};
use mlirformat::dialects::{arith, shape};
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::conversions::Build;
use crate::{Pass, PassCx, PassError};

/// `shape-to-shape-lowering`
#[derive(Default)]
pub struct ShapeToShapeLowering;

impl ShapeToShapeLowering {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for ShapeToShapeLowering {
    fn name(&self) -> &str {
        "shape-to-shape-lowering"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<shape::NumElementsOp>()).collect();
        for op in ops {
            let Some(n) = ssa.op(op).get::<shape::NumElementsOp>() else { continue };
            let ty: Ty = ssa.cfg().interners().legacy_type(n.result).clone();
            let shape_ty = ssa.value(n.shape).ty().clone().into_static();
            let extent = if matches!(shape_ty, TypeData::Shaped(_)) { Ty::INDEX } else { ty.clone() };
            let one = Attribute::of_int(1.into(), Ty::INDEX);
            let mut b = Build::new(ssa, cx.dialects());
            let init = if ty == Ty::INDEX {
                b.value(&arith::Constant { value: one, result: Ty::INDEX, ..Default::default() }, At::Before(op))
            } else {
                let result = b.ssa.cfg().interners().legacy_ty(&ty);
                b.value(&shape::ConstSizeOp { value: one, result, ..Default::default() }, At::Before(op))
            };
            let result = alloc::vec![b.ssa.cfg().interners().legacy_ty(&ty)];
            let reduce = b.op(&shape::ReduceOp { shape: n.shape, init_vals: alloc::vec![init], result, ..Default::default() }, At::Before(op));
            let region = ssa.op(reduce).regions()[0];
            let body = ssa.region_mut(region).add_block();
            ssa.block_mut(body).add_arg(mlircontext::Ty::INDEX, None);
            let h_ty = ssa.cfg().interners().legacy_ty(&extent);
            let dim = ssa.block_mut(body).add_arg(h_ty, None);
            let h_ty = ssa.cfg().interners().legacy_ty(&ty);
            let acc = ssa.block_mut(body).add_arg(h_ty, None);
            let mut b = Build::new(ssa, cx.dialects());
            let result = b.ssa.cfg().interners().legacy_ty(&ty);
            let product = b.value(&shape::MulOp { lhs: dim, rhs: acc, result, ..Default::default() }, At::End(body));
            b.op(&shape::YieldOp { operands: alloc::vec![product], ..Default::default() }, At::End(body));
            let r = ssa.op(reduce).result(0);
            ssa.op_mut(op).replace(&[r]);
        }
        Ok(())
    }
}
