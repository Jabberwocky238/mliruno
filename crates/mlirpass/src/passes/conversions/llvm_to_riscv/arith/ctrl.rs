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

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData};
use mlircontext::At;
use mlirformat::dialects::{cf, func, riscv};

use crate::passes::conversions::Cast;
use mlirformat::dialects::riscv::RiscvPsabi;

use crate::passes::conversions::llvm_lower::NarrowExt;
use crate::passes::conversions::llvm_to_riscv::{Class, Emit, Narrow, call_op, ret};
use crate::{Rewriter, Rule, RuleTable};

/// cf.assert：本块 `bnez arg` 跳到断言之后的块，否则落到只有 `ebreak` 的块
struct Assert<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Assert<X> {
    type Root = cf::Assert;

    fn rewrite(&self, r: &cf::Assert, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(from) = rw.ssa().op(op).parent_block() else { return false };
        let mut e = Emit::<X>::new(rw, op);
        let Some(c) = e.get(ctx, r.arg) else { return false };
        let z = e.zero(ctx);
        let fail = rw.split_block(op);
        let cont = rw.split_block(op);
        rw.create_at(&riscv::Bcond { rs1: c, rs2: z, cond: 1, dest: cont, dest_args: Vec::new(), fall: fail, fall_args: Vec::new(), ..Default::default() }, At::End(from));
        rw.create_at(&riscv::Ebreak::default(), At::End(fail));
        rw.erase(op);
        true
    }
}

/// func.return
struct Return<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Return<X> {
    type Root = func::Return;

    fn rewrite(&self, r: &func::Return, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        ret(rw, op, self.cc, &r.operands, NarrowExt::None)
    }
}

/// 调用：`target` 为符号名（`Ok`）或被调地址（`Err`），结果类型 `results`；转换并替换 `op`
fn lower_call<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: RiscvPsabi<X>, target: Result<String, mlircontext::ValueId>, args: &[mlircontext::ValueId], results: &[Ty]) -> bool {
    let ctx = rw.ctx();
    let mut rets = Vec::with_capacity(results.len());
    for t in results {
        let Some(c) = Class::parts::<X>(ctx, *t) else { return false };
        rets.push(c);
    }
    // 两倍 XLEN 宽的结果只在唯一的结果上做（合成一对）
    if results.len() > 1 && rets.iter().any(|r| r.len() > 1) {
        return false;
    }
    let Some((vals, _)) = call_op(rw, op, cc, target, args, usize::MAX, &rets, Some(Narrow::default()), None) else { return false };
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
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Call<X> {
    type Root = func::Call;

    fn rewrite(&self, r: &func::Call, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let AttrData::SymbolRef(path) = ctx.attr_data(r.callee) else { return false };
        let Some(name) = path.last() else { return false };
        let results: Vec<Ty> = r.results.iter().map(|&t| t.clone()).collect();
        lower_call(rw, op, self.cc, Ok(String::from(ctx.sym_str(*name))), &r.operands, &results)
    }
}

/// func.call_indirect
struct CallIndirect<X> {
    cc: RiscvPsabi<X>,
}

impl<'a, X: RvXlen> Rule<'a> for CallIndirect<X> {
    type Root = func::CallIndirect;

    fn rewrite(&self, r: &func::CallIndirect, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let results: Vec<Ty> = r.results.iter().map(|&t| t.clone()).collect();
        lower_call(rw, op, self.cc, Err(r.callee), &r.callee_operands, &results)
    }
}

/// func.constant：函数的地址（`lla`）
struct Constant<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for Constant<X> {
    type Root = func::Constant;

    fn rewrite(&self, r: &func::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let AttrData::SymbolRef(path) = ctx.attr_data(r.value) else { return false };
        let Some(name) = path.last() else { return false };
        let name = String::from(ctx.sym_str(*name));
        let mut e = Emit::<X>::new(rw, op);
        let v = e.lla(&name);
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// 登记本文件的规则（调用约定 `cc`）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable, cc: RiscvPsabi<X>) {
    t.add(Assert::<X> { _x: core::marker::PhantomData });
    t.add(Return { cc }).add(Call { cc }).add(CallIndirect { cc }).add(Constant::<X> { _x: core::marker::PhantomData });
}
