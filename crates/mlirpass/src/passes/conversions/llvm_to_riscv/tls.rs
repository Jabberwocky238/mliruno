//! 线程局部量（`llvm.intr.threadlocal.address(addressof @x)`）的选指令规则：TLS 的 Local Exec 模型（静态可执行文件里定义的线程局部量），
//! 同 LLVM 的 `-relocation-model=static`：`lui r, %tprel_hi(x)`、`add r, r, tp`、`addi r, r, %tprel_lo(x)`。
//! `add` 上的 `%tprel_add(x)` 只给链接器松弛用，不写。

use mlircontext::{AttrData, OpId};
use mlirformat::dialects::llvm;
use mlirformat::dialects::riscv::{self, Gpr, Hi20, Lo12, Symbol};

use super::emit::{Emit, symbol_name};
use crate::passes::RvXlen;
use crate::passes::conversions::Cast;
use crate::{Rule, RuleRewriter, RuleTable};

struct ThreadlocalAddress<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for ThreadlocalAddress<X> {
    type Root = llvm::ThreadlocalAddressOp;

    fn rewrite(&self, r: &llvm::ThreadlocalAddressOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(def) = rw.ssa().value(r.global).defining_op() else { return false };
        let Some(a) = rw.ssa().op(def).get::<llvm::AddressOfOp>() else { return false };
        let AttrData::SymbolRef(path) = ctx.attr_data(a.global_name) else { return false };
        let Some(name) = path.last() else { return false };
        let sym = Symbol { name: symbol_name(ctx.sym_str(*name)), addend: 0 };
        let mut e = Emit::<X>::new(rw, op);
        let tp = e.live_in(ctx, Gpr::TP);
        let hi = e.v(&riscv::Lui { imm: Hi20::Tprel(sym.clone()), ..Default::default() });
        let base = e.v(&riscv::Add { rs1: hi, rs2: tp, ..Default::default() });
        Cast::replace_with(e.rw, op, &riscv::Addi { rs1: base, imm: Lo12::Tprel(sym), ..Default::default() });
        if !rw.ssa().value(rw.ssa().op(def).results()[0]).has_uses() {
            rw.erase(def);
        }
        true
    }
}

pub(super) fn register<X: RvXlen>(t: &mut RuleTable) {
    t.add(ThreadlocalAddress::<X> { _x: core::marker::PhantomData });
}
