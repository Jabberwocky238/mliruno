//! cf 与 func 的规则：跳转、条件跳转、多路跳转、断言、返回、调用、函数地址。不是 pass。
//!
//! 都用 `llvm_to_riscv` 的部件（跳转的布局、比较合进条件跳转、调用约定都一样，见那里的 `ctrl.rs`）。
//! - `cf.cond_br` 的条件是同块里只给它用的 `arith.cmpi` / `index.cmp` 时合成一条比较跳转。
//! - `cf.assert`：从断言处拆块，条件为假时落到只有 `ebreak` 的块（消息不出）。
//! - `func.call` / `func.call_indirect` 的结果可以有多个（整数依次 `a0`、`a1`，浮点依次 `fa0`、`fa1`）；
//!   `func.return` 同。

use crate::passes::RvXlen;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId};
use mlirformat::At;
use mlirformat::dialects::{arith, cf, func, index, riscv};

use super::super::Cast;
use super::super::llvm_lower::case_values;
use super::super::llvm_to_riscv::{Class, Conv, Emit, Fused, br, call, cond_branch, fused_into_branch, ret, switch};
use super::int::{cmpi_predicate, index_predicate};
use crate::{Rewriter, Rule, RuleTable};

/// cf.br
struct Br<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Br<X> {
    type Root = cf::Br;

    fn rewrite(&self, r: &cf::Br, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        br::<X>(rw, op, r.dest, &r.dest_operands)
    }
}

/// cf.cond_br
struct CondBr<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for CondBr<X> {
    type Root = cf::CondBr;

    fn rewrite(&self, r: &cf::CondBr, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let fused = ssa.value(r.condition).defining_op().filter(|&d| fused_into_branch(rw, d) == Some(op)).and_then(|d| {
            if let Some(c) = ssa.op(d).get::<arith::CmpI>() {
                Some(Fused { cmp: d, predicate: cmpi_predicate(c.predicate), lhs: c.lhs, rhs: c.rhs })
            } else {
                ssa.op(d).get::<index::CmpOp>().map(|c| Fused { cmp: d, predicate: index_predicate(c.pred), lhs: c.lhs, rhs: c.rhs })
            }
        });
        cond_branch::<X>(rw, op, r.condition, fused, (r.true_dest, &r.true_dest_operands), (r.false_dest, &r.false_dest_operands))
    }
}

/// cf.switch
struct Switch<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Switch<X> {
    type Root = cf::Switch;

    fn rewrite(&self, r: &cf::Switch, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ks = case_values(&r.case_values).unwrap_or_default();
        let sizes = r.case_operand_segments.dense_values().unwrap_or_default();
        let sizes: Vec<usize> = (0..ks.len()).map(|i| sizes.get(i).copied().unwrap_or(0) as usize).collect();
        switch::<X>(rw, op, r.flag, &ks, &r.case_destinations, &sizes, &r.case_operands, (r.default_destination, &r.default_operands))
    }
}

/// cf.assert：本块 `bnez arg` 跳到断言之后的块，否则落到只有 `ebreak` 的块
struct Assert<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Assert<X> {
    type Root = cf::Assert;

    fn rewrite(&self, r: &cf::Assert, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = rw.ssa().op(op).parent_block() else { return false };
        let mut e = Emit::<X>::new(rw, op);
        let Some(c) = e.get(r.arg) else { return false };
        let z = e.zero();
        let fail = rw.split_block(op);
        let cont = rw.split_block(op);
        rw.create_at(&riscv::Bcond { rs1: c, rs2: z, cond: 1, dest: cont, dest_args: Vec::new(), fall: fail, fall_args: Vec::new() }, At::End(from));
        rw.create_at(&riscv::Ebreak::default(), At::End(fail));
        rw.erase(op);
        true
    }
}

/// func.return
struct Return<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Return<X> {
    type Root = func::Return;

    fn rewrite(&self, r: &func::Return, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        ret(rw, op, self.cc, &r.operands)
    }
}

/// 调用：`target` 为符号名（`Ok`）或被调地址（`Err`），结果类型 `results`；转换并替换 `op`
fn lower_call<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv<X>, target: Result<String, mlircontext::ValueId>, args: &[mlircontext::ValueId], results: &[mlircontext::Type<'_>]) -> bool {
    let mut rets = Vec::with_capacity(results.len());
    for t in results {
        let Some(c) = Class::parts(t, X::BITS) else { return false };
        rets.push(c);
    }
    // 两倍 XLEN 宽的结果只在唯一的结果上做（合成一对）
    if results.len() > 1 && rets.iter().any(|r| r.len() > 1) {
        return false;
    }
    let Some(vals) = call(rw, op, cc, target, args, usize::MAX, &rets) else { return false };
    if vals.is_empty() {
        rw.erase(op);
    } else if rets.iter().all(|r| r.len() == 1) {
        Cast::replace(rw, op, &vals);
    } else {
        Cast::replace_many(rw, op, &vals);
    }
    true
}

/// func.call
struct Call<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Call<X> {
    type Root = func::Call;

    fn rewrite(&self, r: &func::Call, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Attribute::SymbolRef(path) = &r.callee else { return false };
        let Some(name) = path.last() else { return false };
        lower_call(rw, op, self.cc, Ok(String::from(&**name)), &r.operands, &r.results)
    }
}

/// func.call_indirect
struct CallIndirect<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for CallIndirect<X> {
    type Root = func::CallIndirect;

    fn rewrite(&self, r: &func::CallIndirect, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        lower_call(rw, op, self.cc, Err(r.callee), &r.callee_operands, &r.results)
    }
}

/// func.constant：函数的地址（`lla`）
struct Constant<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Constant<X> {
    type Root = func::Constant;

    fn rewrite(&self, r: &func::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Attribute::SymbolRef(path) = &r.value else { return false };
        let Some(name) = path.last() else { return false };
        let name = String::from(&**name);
        let mut e = Emit::<X>::new(rw, op);
        let v = e.lla(&name);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 登记本文件的规则（调用约定 `cc`）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable, cc: Conv<X>) {
    t.add(Br::<X> { _x: core::marker::PhantomData }).add(CondBr::<X> { _x: core::marker::PhantomData }).add(Switch::<X> { _x: core::marker::PhantomData }).add(Assert::<X> { _x: core::marker::PhantomData });
    t.add(Return { cc }).add(Call { cc }).add(CallIndirect { cc }).add(Constant::<X> { _x: core::marker::PhantomData });
}
