//! `ShapeToShapeLowering`（`shape-to-shape-lowering`）：`shape.num_elements` 改写成 `shape.reduce`——初值 1，
//! 每一维把累积值乘上这一维的长度（上游 `ShapeToShapeLowering.cpp`）。
//!
//! - 初值按结果类型物化（同 `ShapeDialect::materializeConstant`）：`index` 用 `arith.constant`，`!shape.size` 用
//!   `shape.const_size`。
//! - `shape.reduce` 体的块参数同上游 `ReduceOp::build`：维序号（`index`）、维长（形状是 `!shape.shape` 时为
//!   `!shape.size`，否则 `index`）、累积值。

use mlirformat::Shaped;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, OpId, Ty};
use mlirformat::dialects::{arith, shape};
use mlircontext::At;

use crate::{Pass, PassError, PassRewriter};

/// `shape-to-shape-lowering`
#[derive(Default)]
pub struct ShapeToShapeLowering;

impl ShapeToShapeLowering {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for ShapeToShapeLowering {
    fn name(&self) -> &str {
        "shape-to-shape-lowering"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let ops: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<shape::NumElementsOp>()).collect();
        for op in ops {
            let Some(n) = rw.ssa().op(op).get::<shape::NumElementsOp>() else { continue };
            let ty: Ty = n.result;
            let shape_ty = rw.ssa().value(n.shape).ty();
            let extent = if Shaped::of(shape_ty, ctx).is_some() { Ty::INDEX } else { ty };
            let one = ctx.attr(AttrData::int(1.into(), Some(Ty::INDEX)));
            let init = if ty == Ty::INDEX {
                rw.new_value(&arith::Constant { value: one, result: Ty::INDEX, ..Default::default() }, At::Before(op))
            } else {
                let result = ty;
                rw.new_value(&shape::ConstSizeOp { value: one, result, ..Default::default() }, At::Before(op))
            };
            let result = alloc::vec![ty];
            let reduce = rw.create_at(&shape::ReduceOp { shape: n.shape, init_vals: alloc::vec![init], result, ..Default::default() }, At::Before(op));
            let region = rw.ssa().op(reduce).regions()[0];
            let body = rw.add_block(region);
            rw.add_arg(body, mlircontext::Ty::INDEX);
            let dim = rw.add_arg(body, extent);
            let acc = rw.add_arg(body, ty);
            let result = ty;
            let product = rw.new_value(&shape::MulOp { lhs: dim, rhs: acc, result, ..Default::default() }, At::End(body));
            rw.create_at(&shape::YieldOp { operands: alloc::vec![product], ..Default::default() }, At::End(body));
            let r = rw.ssa().op(reduce).results()[0];
            rw.replace(op, &[r]);
        }
        Ok(())
    }
}
