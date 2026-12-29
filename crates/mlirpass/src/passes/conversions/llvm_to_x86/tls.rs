//! 线程局部量（`llvm.intr.threadlocal.address(addressof @x)`）的选指令规则：TLS 的 Local Exec 模型（静态可执行文件里定义的线程局部量），
//! 同 LLVM 的 `-relocation-model=static`：`mov r, qword ptr fs:[0]`（线程指针，Variant 2 的 TCB 头一个字指向自己）、
//! `lea r, [r + x@TPOFF]`（[`x86::LeaTpoff`]，重定位 `R_X86_64_TPOFF32`）。
//! 共享库 / PIE 要的 General / Local Dynamic、Initial Exec 还没做（链接器把它们松弛成 Local Exec 的那部分已有）。

use mlircontext::{Attr, AttrData, OpId};
use mlirformat::dialects::llvm;
use mlirformat::dialects::x86::{self, Addr, PcRel, Symbol};

use crate::passes::conversions::Cast;
use super::emit::{Emit, XV};
use crate::{Rewriter, Rule, RuleTable};

/// `fs` 的段号（`Addr::seg`：0..5 依次 es cs ss ds fs gs）
const FS: u8 = 4;

struct ThreadlocalAddress;

impl<'a> Rule<'a> for ThreadlocalAddress {
    type Root = llvm::ThreadlocalAddressOp;

    fn rewrite(&self, r: &llvm::ThreadlocalAddressOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(def) = rw.ssa().value(r.global).defining_op() else { return false };
        let Some(a) = rw.ssa().op(def).get::<llvm::AddressOfOp>() else { return false };
        let AttrData::SymbolRef(path) = ctx.attr_data(a.global_name) else { return false };
        let Some(name) = path.last() else { return false };
        let sym = Symbol { name: alloc::string::String::from(ctx.sym_str(*name)), addend: 0 };
        let mut e = Emit::new(rw, op);
        let tp = e.v(&x86::MovRm { base: None, index: None, addr: Addr { seg: Some(FS), ..Addr::default() }, rd: XV, ..Default::default() });
        let v = e.v(&x86::LeaTpoff { base: tp, target: PcRel::Symbol(sym), dst: XV, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        if !rw.ssa().value(rw.ssa().op(def).results()[0]).has_uses() {
            rw.erase(def);
        }
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(ThreadlocalAddress);
}
