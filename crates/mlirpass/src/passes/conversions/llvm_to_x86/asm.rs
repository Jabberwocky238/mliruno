//! `llvm.inline_asm` 的选指令规则（x86-64）。不是 pass。约定与公共部分见 [`AsmTemplate`]。
//!
//! 做法同 aarch64（`llvm_to_aarch64/asm.rs`）：模板整段读入、编成机器码（[`Rewriter::assemble_asm`]），换成一个
//! [`x86::AsmBlob`]：各操作数拷进约束给的物理寄存器作它的读，写是约束给的输出、段内另外写到的寄存器（clobber）与标志；
//! 输出拷回虚拟寄存器。通用寄存器总按 64 位拷（i8 / i16 / i32 的高位本来就不定义），xmm 按整个寄存器拷。
//! 和 aarch64 不同，段内读了约束没给的寄存器也照编（同 LLVM 不检查）：`cpuid` 的模板先把 rbx 存进约束给的寄存器、
//! 执行完再换回来，读到的 rbx 不是编译器给的值；rbx 被写过所以列进写，寄存器分配按被调用者保存的规矩存取。
//! 不支持：引用段外符号、放不进一个寄存器的操作数、写到通用寄存器 / xmm / 标志以外的寄存器。

use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId, Context};
use mlirformat::Reg;
use mlirformat::dialects::llvm;
use mlirformat::dialects::x86::{self, Eflags, Gpr, VecWidth, Vreg};

use crate::passes::conversions::Cast;
use super::emit::{Class, Emit, VV, XV, phys, xmm};
use crate::behaviors::{AsmReg, AsmTemplate, ISel as _};
use crate::{Rewriter, Rule, RuleTable};

/// 寄存器名（任一宽度的通用寄存器 `rax` / `eax` / `al` …，`xmm` / `ymm` / `zmm`）的号
fn reg_key(name: &str) -> Option<AsmReg> {
    if let Some(g) = Gpr::from_asm(name) {
        return g.num.map(|n| (false, n));
    }
    Vreg::from_asm(name).and_then(|v| v.num).map(|n| (true, n))
}

/// 寄存器类型的号；标志为 `None`，别的寄存器类为 `Err`
fn type_key(ctx: &Context, t: Ty) -> Result<Option<AsmReg>, ()> {
    if let Ok(g) = Gpr::from_type(ctx, t) {
        return g.num.map(|n| Some((false, n))).ok_or(());
    }
    if let Ok(v) = Vreg::from_type(ctx, t) {
        return v.num.map(|n| Some((true, n))).ok_or(());
    }
    if Eflags::from_type(ctx, t).is_ok() {
        return Ok(None);
    }
    Err(())
}

/// 号对应的物理寄存器类型（通用寄存器 64 位、向量寄存器 xmm）
fn def_type(ctx: &Context, k: AsmReg) -> Ty {
    if k.0 { Vreg::new(VecWidth::X, k.1).ty(ctx) } else { Gpr::q(k.1).into() }
}

struct InlineAsm;

impl<'a> Rule<'a> for InlineAsm {
    type Root = llvm::InlineAsmOp;

    fn rewrite(&self, r: &llvm::InlineAsmOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(t) = AsmTemplate::of(ctx, r, reg_key) else { return false };
        let Some(classes) = r.res.iter().map(|ty| Class::of(ctx, *ty)).collect::<Option<Vec<_>>>() else { return false };
        if classes.iter().zip(&t.outs).any(|(c, k)| c.xmm() != k.0) {
            return false;
        }
        // 整段编码：读不通、引用段外符号就不转换（留给"没能转换"报错）
        let Ok((code, _live_in, written)) = rw.assemble_asm("x86", &t.src) else { return false };
        let mut e = Emit::new(rw, op);
        // 操作数拷进各自的物理寄存器
        let mut given: Vec<ValueId> = Vec::with_capacity(t.ins.len());
        for (&k, &v) in t.ins.iter().zip(&r.operands) {
            let Some(x) = e.get(v) else { return false };
            given.push(if k.0 { e.fmv_to(x, xmm(k.1)) } else { e.mv_to(x, phys(k.1)) });
        }
        // 写：约束给的输出在前，段内另外写到的寄存器、标志在后
        let mut defs: Vec<Ty> = t.outs.iter().map(|&k| def_type(ctx, k)).collect();
        let mut seen: Vec<AsmReg> = t.outs.clone();
        for w in &written {
            let Ok(k) = type_key(ctx, *w) else { return false };
            // 标志统一放最后；rsp 不是可分配的寄存器
            let Some(k) = k.filter(|k| *k != (false, 4)) else { continue };
            if !seen.contains(&k) {
                seen.push(k);
                defs.push(def_type(ctx, k));
            }
        }
        defs.push(Eflags.into());
        // 结果类型存驻留句柄（T45 S3b）
        let defs: Vec<mlircontext::Ty> = {
            let ctx = e.rw.ssa().ctx();
            defs.iter().map(|t| t).copied().collect()
        };
        let blob = x86::AsmBlob { code: x86::AsmBlob::code_attr(ctx, &code), implicit: given, defs, ..Default::default() };
        let b = e.rw.create(&blob, op);
        let results = e.rw.ssa().op(b).results().to_vec();
        let vals: Vec<ValueId> = results.iter().zip(&classes).map(|(&phys, c)| if c.xmm() { e.fmv_to(phys, VV) } else { e.mv_to(phys, XV) }).collect();
        Cast::replace(e.rw, op, &vals);
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(InlineAsm);
}
