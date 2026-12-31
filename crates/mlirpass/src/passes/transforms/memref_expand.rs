//! `MemRefExpand`：`memref.reshape`（形状操作数是静态长度的 memref）展开成逐维 `memref.load` 取大小、
//! 再 `memref.reinterpret_cast`（MLIR 的 `-memref-expand`，`ExpandOps.cpp`）。同上游是部分转换：新建的常量不合并、不折叠。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, OpId, Ty, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, memref};
use mlircontext::At;

use crate::{Pass, PassError, PassRewriter};

/// 展开 `memref.reshape`
#[derive(Default)]
pub struct MemRefExpand;

impl<E: Executor + Sync> Pass<E> for MemRefExpand {
    fn name(&self) -> &str {
        "memref-expand"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let ssa = rw.ssa();
        let reshapes: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<memref::ReshapeOp>()).collect();
        for r in reshapes {
            expand(rw, r);
        }
        Ok(())
    }
}

fn expand(rw: &mut PassRewriter<'_, '_>, op: OpId) {
    let ctx = rw.ctx();
    let Some(r) = rw.ssa().op(op).get::<memref::ReshapeOp>() else { return };
    let Some(&[rank]) = Shaped::dims_of(rw.ssa().value(r.shape).ty(), ctx).as_deref() else { return };
    if rank < 0 {
        return;
    }
    let Some(dims) = Shaped::dims_of(r.result, ctx) else { return };
    let rank = rank as usize;
    let shape_elem = ctx.elem(rw.ssa().value(r.shape).ty());
    let at = At::Before(op);
    // 每一维：（大小的动态值或静态值, 步长的动态值或静态值）
    let mut sizes: Vec<Result<ValueId, i64>> = vec![Err(0); rank];
    let mut strides: Vec<Result<ValueId, i64>> = vec![Err(0); rank];
    let mut stride: Option<ValueId> = None;
    let mut static_stride = 1i64;
    for i in (0..rank).rev() {
        let dynamic = dims[i] == i64::MIN;
        let size = if dynamic {
            let c = rw.index_const(ctx, i as i64, at);
            let result_ty = shape_elem;
            let mut s = rw.new_value(&memref::LoadOp { memref: r.shape, indices: vec![c], result: result_ty, ..Default::default() }, at);
            if shape_elem != Ty::INDEX {
                s = rw.new_value(&arith::IndexCast { input: s, out: Ty::INDEX, ..Default::default() }, at);
            }
            sizes[i] = Ok(s);
            s
        } else {
            sizes[i] = Err(dims[i]);
            rw.index_const(ctx, dims[i], at)
        };
        strides[i] = stride.ok_or(static_stride);
        if i > 0 {
            if let Some(s) = stride {
                stride = Some(rw.new_value(&arith::MulI { lhs: s, rhs: size, result: Ty::INDEX, ..Default::default() }, at));
            } else if dynamic {
                let c = rw.index_const(ctx, static_stride, at);
                stride = Some(rw.new_value(&arith::MulI { lhs: c, rhs: size, result: Ty::INDEX, ..Default::default() }, at));
            } else {
                static_stride *= dims[i];
            }
        }
    }
    let split = |xs: &[Result<ValueId, i64>]| -> (Vec<ValueId>, Attr) {
        let dynamic = xs.iter().filter_map(|x| x.ok()).collect();
        let stat: Vec<i64> = xs.iter().map(|x| x.err().unwrap_or(i64::MIN)).collect();
        (dynamic, ctx.dense_i64(&stat))
    };
    let (sizes, static_sizes) = split(&sizes);
    let (strides, static_strides) = split(&strides);
    let cast = memref::ReinterpretCastOp {
        source: r.source,
        offsets: Vec::new(),
        static_offsets: ctx.dense_i64(&[0]),
        sizes,
        static_sizes,
        strides,
        static_strides,
        result: r.result,
        ..Default::default()
    };
    let v = rw.new_value(&cast, at);
    let old = rw.ssa().op(op).results()[0];
    rw.replace_all_uses(old, v);
    rw.erase(op);
}
