//! `MemRefExpand`：`memref.reshape`（形状操作数是静态长度的 memref）展开成逐维 `memref.load` 取大小、
//! 再 `memref.reinterpret_cast`（MLIR 的 `-memref-expand`，`ExpandOps.cpp`）。同上游是部分转换：新建的常量不合并、不折叠。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::{ApInt, Const, Shaped};
use mlirformat::dialects::{arith, memref};
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::conversions::Build;
use crate::{Pass, PassCx, PassError};

/// 展开 `memref.reshape`
#[derive(Default)]
pub struct MemRefExpand;

impl Pass for MemRefExpand {
    fn name(&self) -> &str {
        "memref-expand"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let reshapes: Vec<OpId> = ssa.op(op).preorder().into_iter().filter(|&o| ssa.op(o).is::<memref::ReshapeOp>()).collect();
        let mut b = Build::new(ssa, cx.dialects());
        for r in reshapes {
            expand(&mut b, r);
        }
        Ok(())
    }
}

fn index(b: &mut Build<'_, '_>, k: i64, at: OpId) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
    b.value(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, At::Before(at))
}

fn expand(b: &mut Build<'_, '_>, op: OpId) {
    let ctx = &b.ssa.ctx().clone();
    let Some(r) = b.ssa.op(op).get::<memref::ReshapeOp>() else { return };
    let Some(&[rank]) = Shaped::dims_of(b.ssa.value(r.shape).ty(), ctx).as_deref() else { return };
    if rank < 0 {
        return;
    }
    let Some(dims) = Shaped::dims_of(r.result, ctx) else { return };
    let rank = rank as usize;
    let shape_elem = ctx.elem(b.ssa.value(r.shape).ty()).clone();
    let at = At::Before(op);
    // 每一维：（大小的动态值或静态值, 步长的动态值或静态值）
    let mut sizes: Vec<Result<ValueId, i64>> = vec![Err(0); rank];
    let mut strides: Vec<Result<ValueId, i64>> = vec![Err(0); rank];
    let mut stride: Option<ValueId> = None;
    let mut static_stride = 1i64;
    for i in (0..rank).rev() {
        let dynamic = dims[i] == i64::MIN;
        let size = if dynamic {
            let c = index(b, i as i64, op);
            let result_ty = shape_elem;
            let mut s = b.value(&memref::LoadOp { memref: r.shape, indices: vec![c], result: result_ty, ..Default::default() }, at);
            if shape_elem != Ty::INDEX {
                s = b.value(&arith::IndexCast { input: s, out: Ty::INDEX, ..Default::default() }, at);
            }
            sizes[i] = Ok(s);
            s
        } else {
            sizes[i] = Err(dims[i]);
            index(b, dims[i], op)
        };
        strides[i] = stride.ok_or(static_stride);
        if i > 0 {
            if let Some(s) = stride {
                stride = Some(b.value(&arith::MulI { lhs: s, rhs: size, result: Ty::INDEX, ..Default::default() }, at));
            } else if dynamic {
                let c = index(b, static_stride, op);
                stride = Some(b.value(&arith::MulI { lhs: c, rhs: size, result: Ty::INDEX, ..Default::default() }, at));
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
        result: r.result.clone(),
        ..Default::default()
    };
    let v = b.value(&cast, at);
    let old = b.ssa.op(op).results()[0];
    b.ssa.value_mut(old).replace_all_uses(v);
    b.ssa.op_mut(op).erase();
}
