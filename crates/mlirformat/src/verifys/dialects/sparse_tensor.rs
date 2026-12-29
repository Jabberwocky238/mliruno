//! sparse_tensor 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `SparseTensorDialect.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrTrait, Context, OpId, RegionId, StaticSingleAssignment, Traits, Ty, ValueId};

use crate::{AffineExpr, AffineMap, ContextConstraint, Printer, VerifyMsg};
use crate::dialects::arith;
use crate::dialects::sparse_tensor::YieldOp;
use crate::shaped::Shaped;
use crate::traits::{SparseTy, Stt};

/// 值由 `arith.constant` 定义时的整数（上游 `getConstantIntValue`）
fn const_int(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<i64> {
    let c = ssa.value(v).defining::<arith::Constant>()?;
    ssa.cfg().interners().attr_data(c.value).as_i64()
}

/// `sparse_tensor.lvl`（`LvlOp::verify`）
pub struct Lvl;

impl ContextConstraint<(&ValueId, &ValueId)> for Lvl {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (source, index): (&ValueId, &ValueId)) -> Result<(), crate::VerifyMsg> {
        let (Some(l), Some(stt)) = (const_int(ssa, *index), Stt::of(ssa.cfg().interners(), ssa.value(*source).ty())) else { return Ok(()) };
        if l as u64 >= stt.lvl_rank() as u64 {
            return Err(VerifyMsg::plain(String::from("Level index exceeds the rank of the input sparse tensor")));
        }
        Ok(())
    }
}

/// `verifyNumBlockArgs`：region（非空时）的参数个数与类型、以 `sparse_tensor.yield` 结尾、产出一个 `output` 类型的值
fn block_args(ctx: &Context, ssa: &StaticSingleAssignment<'_>, r: RegionId, name: &str, inputs: &[Ty], output: Ty) -> Result<(), crate::VerifyMsg> {
    let Some(&b) = ssa.region(r).blocks().first() else { return Ok(()) };
    let args = ssa.block(b).args();
    if args.len() != inputs.len() {
        return Err(VerifyMsg::plain(format!("{name} region must have exactly {} arguments", inputs.len())));
    }
    if let Some(i) = args.iter().zip(inputs).position(|(a, t)| ssa.value(*a).ty() != *t) {
        return Err(VerifyMsg::plain(format!("{name} region argument {} type mismatch", i + 1)));
    }
    let Some(last) = ssa.block(b).last_op().filter(|o| ctx.has_trait(ssa.op(*o).data(), Traits::IS_TERMINATOR)) else {
        return Err(VerifyMsg::plain(format!("{name} region must end with a terminator")));
    };
    let Some(y) = ssa.op(last).get::<YieldOp>() else { return Err(VerifyMsg::plain(format!("{name} region must end with sparse_tensor.yield"))) };
    if !matches!(&y.results[..], [v] if ssa.value(*v).ty() == output) {
        return Err(VerifyMsg::plain(format!("{name} region yield type mismatch")));
    }
    Ok(())
}

fn region_empty(ssa: &StaticSingleAssignment<'_>, r: RegionId) -> bool {
    ssa.region(r).blocks().is_empty()
}

/// `sparse_tensor.binary`（`BinaryOp::verify`）
pub struct Binary;

type BinaryArgs<'f> = (&'f ValueId, &'f ValueId, &'f bool, &'f bool, &'f RegionId, &'f RegionId, &'f RegionId, Ty);

impl ContextConstraint<BinaryArgs<'_>> for Binary {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (x, y, left_id, right_id, overlap, left, right, out): BinaryArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (lt, rt) = (ssa.value(*x).ty(), ssa.value(*y).ty());
        block_args(ctx, ssa, *overlap, "overlap", &[lt, rt], out)?;
        if !region_empty(ssa, *left) {
            block_args(ctx, ssa, *left, "left", &[lt], out)?;
        } else if *left_id && lt != out {
            return Err(VerifyMsg::plain(String::from("left=identity requires first argument to have the same type as the output")));
        }
        if !region_empty(ssa, *right) {
            block_args(ctx, ssa, *right, "right", &[rt], out)?;
        } else if *right_id && rt != out {
            return Err(VerifyMsg::plain(String::from("right=identity requires second argument to have the same type as the output")));
        }
        Ok(())
    }
}

/// `sparse_tensor.unary`（`UnaryOp::verify`）
pub struct Unary;

impl ContextConstraint<(&ValueId, &RegionId, &RegionId, Ty)> for Unary {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (x, present, absent, out): (&ValueId, &RegionId, &RegionId, Ty)) -> Result<(), crate::VerifyMsg> {
        block_args(ctx, ssa, *present, "present", &[ssa.value(*x).ty()], out)?;
        let Some(&ab) = ssa.region(*absent).blocks().first() else { return Ok(()) };
        block_args(ctx, ssa, *absent, "absent", &[], out)?;
        let parent = ssa.op(op).parent_block();
        let Some(y) = ssa.block(ab).last_op().and_then(|o| ssa.op(o).get::<YieldOp>()) else { return Ok(()) };
        let v = y.results[0];
        match ssa.value(v).def() {
            mlircontext::Def::Arg(b, _) if Some(b) == parent => Err(VerifyMsg::plain(String::from("absent region cannot yield linalg argument"))),
            mlircontext::Def::Result(d, _) => {
                let blk = ssa.op(d).parent_block();
                if !ssa.op(d).is::<arith::Constant>() && (blk == Some(ab) || blk == parent) {
                    return Err(VerifyMsg::plain(String::from("absent region cannot yield locally computed value")));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// `sparse_tensor.reduce`（`ReduceOp::verify`）
pub struct Reduce;

impl ContextConstraint<(&ValueId, &RegionId)> for Reduce {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (x, r): (&ValueId, &RegionId)) -> Result<(), crate::VerifyMsg> {
        let t = ssa.value(*x).ty();
        block_args(ctx, ssa, *r, "reduce", &[t, t], t)
    }
}

/// `sparse_tensor.select`（`SelectOp::verify`）
pub struct Select;

impl ContextConstraint<(&ValueId, &RegionId)> for Select {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (x, r): (&ValueId, &RegionId)) -> Result<(), crate::VerifyMsg> {
        block_args(ctx, ssa, *r, "select", &[ssa.value(*x).ty()], Ty::I1)
    }
}

/// `sparse_tensor.push_back`：`value` 是 `inBuffer` 的元素类型（ODS 谓词），`n` 是常量时不小于 1（`PushBackOp::verify`）
pub struct PushBack;

impl ContextConstraint<(&ValueId, &ValueId, &Option<ValueId>)> for PushBack {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (in_buffer, value, n): (&ValueId, &ValueId, &Option<ValueId>)) -> Result<(), crate::VerifyMsg> {
        let itn = ssa.cfg().interners();
        if SparseTy::memref_elem(itn, ssa.value(*in_buffer).ty()).is_some_and(|e| e != ssa.value(*value).ty()) {
            return Err(String::from("failed to verify that value type matches element type of inBuffer").into());
        }
        if n.and_then(|n| const_int(ssa, n)).is_some_and(|n| n < 1) {
            return Err(String::from("n must be not less than 1").into());
        }
        Ok(())
    }
}

/// `sparse_tensor.foreach`（`ForeachOp::verify`）
pub struct Foreach;

impl ContextConstraint<(&ValueId, &Vec<ValueId>, &Option<Attr>, &RegionId, &Vec<Ty>)> for Foreach {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (tensor, init, order, region, results): (&ValueId, &Vec<ValueId>, &Option<Attr>, &RegionId, &Vec<Ty>)) -> Result<(), crate::VerifyMsg> {
        let itn = ssa.cfg().interners();
        let Some(t) = Stt::of(itn, ssa.value(*tensor).ty()) else { return Ok(()) };
        let Some(&b) = ssa.region(*region).blocks().first() else { return Ok(()) };
        let args = ssa.block(b).args();
        let rank = t.dim_rank();
        if let Some(m) = order.and_then(|a| AffineMap::of(a, itn)) {
            if m.dims as usize != t.lvl_rank() {
                return Err(VerifyMsg::plain(String::from("Level traverse order does not match tensor's level rank")));
            }
        }
        if rank + 1 + init.len() != args.len() {
            return Err(VerifyMsg::plain(String::from("Unmatched number of arguments in the block")));
        }
        if results.len() != init.len() {
            return Err(VerifyMsg::plain(String::from("Mismatch in number of init arguments and results")));
        }
        if init.iter().zip(results).any(|(v, &t)| ssa.value(*v).ty() != t) {
            return Err(VerifyMsg::plain(String::from("Mismatch in types of init arguments and results")));
        }
        if let Some(y) = ssa.block(b).last_op().and_then(|o| ssa.op(o).get::<YieldOp>()) {
            if y.results.len() != results.len() || y.results.iter().zip(results).any(|(v, &t)| ssa.value(*v).ty() != t) {
                return Err(VerifyMsg::plain(String::from("Mismatch in types of yield values and results")));
            }
        }
        if let Some(d) = (0..rank).find(|&d| ssa.value(args[d]).ty() != mlircontext::Ty::INDEX) {
            return Err(VerifyMsg::plain(format!("Expecting Index type for argument at index {d}")));
        }
        let value_ty = ssa.value(args[rank]).ty();
        if value_ty != t.elem {
            return Err(VerifyMsg::plain(format!("Unmatched element type between input tensor and block argument, expected:{}, got: {value_ty}", Printer::type_text(itn, t.elem), value_ty = Printer::type_text(itn, value_ty))));
        }
        Ok(())
    }
}

/// `sparse_tensor.sort`（`SortOp::verify`）
pub struct Sort;

impl ContextConstraint<(&ValueId, &ValueId, &Vec<ValueId>, &Attr, &Option<Attr>)> for Sort {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (n, xy, ys, perm, ny): (&ValueId, &ValueId, &Vec<ValueId>, &Attr, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        let itn = ssa.cfg().interners();
        let Some(m) = AffineMap::of(*perm, itn) else { return Ok(()) };
        let nx = m.dims as i64;
        if nx < 1 {
            return Err(VerifyMsg::plain(format!("Expected rank(perm_map) > 1, got {nx}")));
        }
        let mut seen = alloc::vec![false; m.dims as usize];
        let perm_ok = m.results.len() == m.dims as usize
            && m.results.iter().all(|e| match e {
                AffineExpr::Dim(d) => !core::mem::replace(&mut seen[*d as usize], true),
                _ => false,
            });
        if !perm_ok {
            return Err(VerifyMsg::plain(format!("Expected a permutation map, got {m}")));
        }
        let Some(n) = const_int(ssa, *n) else { return Ok(()) };
        let check = |v: ValueId, min: i64, msg: &str| -> Result<(), crate::VerifyMsg> {
            let sh = Shaped::dims_of(ssa.value(v).ty(), itn).and_then(|d| d.first().copied()).unwrap_or(Shaped::DYNAMIC);
            if sh != Shaped::DYNAMIC && sh < min {
                return Err(VerifyMsg::plain(format!("{msg} got {sh} < {min}")));
            }
            Ok(())
        };
        let ny = ny.and_then(|a| itn.attr_data(a).as_i64()).unwrap_or(0);
        check(*xy, n * (nx + ny), "Expected dimension(xy) >= n * (rank(perm_map) + ny)")?;
        for y in ys {
            check(*y, n, "Expected dimension(y) >= n")?;
        }
        Ok(())
    }
}
