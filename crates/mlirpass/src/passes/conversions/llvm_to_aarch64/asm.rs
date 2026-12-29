//! `llvm.inline_asm` 的选指令规则。不是 pass。
//!
//! 约定与公共部分（取模板与约束、拆约束、改写数字本地标签）见 [`AsmTemplate`]。
//!
//! 做法（同 LLVM：内联汇编对编译器不透明，集成汇编器出字节）：数字本地标签改名后，模板整段读入、编成机器码
//! （[`Rewriter::assemble_asm`]，段内标签与跳转在段内解析），换成一个 [`aarch64::AsmBlob`]：各操作数拷进约束给的物理寄存器作它的读，
//! 写是约束给的输出、段内另外写到的寄存器（clobber）与标志 NZCV；输出按值的约定拷回虚拟寄存器（`i1` 取最低位）。
//! 物理寄存器的值是寄存器分配的固定约束，所以与周围代码的冲突由寄存器分配处理；`svc` 的读写也就是约束给的这些。
//! 不支持：模板读了约束没给的寄存器、引用段外符号、`i128` / 向量以外放不进一个寄存器的操作数。

use mlirformat::Reg;
use crate::behaviors::{AsmTemplate};
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::aarch64::{self, DataReg, FpSize, Fpr, Gpr, Nzcv};
use mlirformat::dialects::llvm;

use crate::behaviors::ISel as _;
use crate::passes::conversions::Cast;
use super::emit::{Class, Emit, XV};
use crate::{Rewriter, Rule, RuleTable};

/// 寄存器的号：（是否浮点 / 向量寄存器，编号）
fn key(r: DataReg) -> Option<(bool, u8)> {
    match r {
        DataReg::Gpr(g) => Some((false, g.num?)),
        DataReg::Fpr(f) => Some((true, f.num?)),
    }
}

/// 约束里的寄存器名 `x9` / `w9` / `v16` / `d16` …… 的号
fn reg_key(name: &str) -> Option<(bool, u8)> {
    let (c, n) = name.split_at(1);
    let n: u8 = n.parse().ok().filter(|&n| n <= 31)?;
    match c {
        "x" | "w" => Some((false, n)),
        "v" | "q" | "d" | "s" | "h" | "b" => Some((true, n)),
        _ => None,
    }
}

/// 把 `x` 拷进类型 `ty` 所指的物理寄存器（通用寄存器总按 64 位拷）
fn copy_in(ctx: &Context, e: &mut Emit<'_, '_, '_>, x: ValueId, r: DataReg) -> ValueId {
    match r {
        DataReg::Gpr(g) => e.mv_to(ctx, x, Gpr { wide: true, num: g.num }),
        DataReg::Fpr(f) => e.fmv_to(x, f),
    }
}

struct InlineAsm;

impl<'a> Rule<'a> for InlineAsm {
    type Root = llvm::InlineAsmOp;

    fn rewrite(&self, r: &llvm::InlineAsmOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(AsmTemplate { src, outs, ins }) = AsmTemplate::of(ctx, r, reg_key) else { return false };
        let Some(classes) = r.res.iter().map(|&t| Class::of(ctx, t)).collect::<Option<Vec<_>>>() else { return false };
        // 整段编码：读不通、引用段外符号就不转换（留给"没能转换"报错）
        let Ok((code, live_in, written)) = rw.assemble_asm("aarch64", &src) else { return false };
        let mut e = Emit::new(rw, op);
        // 操作数拷进各自的物理寄存器
        let mut given: Vec<((bool, u8), ValueId)> = Vec::with_capacity(ins.len());
        for (&k, &v) in ins.iter().zip(&r.operands) {
            let Some(x) = e.get(v) else { return false };
            let ty: DataReg = if k.0 { DataReg::Fpr(Fpr { size: fp_size(ctx, &e, x), num: Some(k.1) }) } else { DataReg::Gpr(Gpr { wide: true, num: Some(k.1) }) };
            given.push((k, copy_in(ctx, &mut e, x, ty)));
        }
        // 段内先读后写的寄存器都要由约束给出（零寄存器不算）
        for t in &live_in {
            let Ok(reg) = DataReg::from_type(ctx, *t) else { return false };
            let Some(k) = key(reg) else { return false };
            // 31 号通用寄存器（零寄存器 / sp）不是约束给的输入：`cset w1, ne` 即 `csinc w1, wzr, wzr, eq`
            if !k.0 && k.1 == 31 {
                continue;
            }
            if !given.iter().any(|(g, _)| *g == k) {
                return false;
            }
        }
        // 写：约束给的输出在前（按结果的值类），段内另外写到的寄存器、标志在后
        let mut defs: Vec<Ty> = Vec::with_capacity(outs.len() + written.len() + 1);
        for (&(f, n), c) in outs.iter().zip(&classes) {
            defs.push(if f { Fpr { size: c.fp_reg().unwrap_or(FpSize::Q), num: Some(n) }.into() } else { Gpr { wide: true, num: Some(n) }.into() });
        }
        let mut seen: Vec<(bool, u8)> = outs.clone();
        for t in &written {
            let Some(k) = DataReg::from_type(ctx, *t).ok().and_then(key) else { continue };
            // 零寄存器 / SP 不是可分配的寄存器
            if !k.0 && k.1 == 31 || seen.contains(&k) {
                continue;
            }
            seen.push(k);
            defs.push(if k.0 { Fpr { size: FpSize::Q, num: Some(k.1) }.into() } else { Gpr { wide: true, num: Some(k.1) }.into() });
        }
        defs.push(Nzcv.into());
        // 结果类型存驻留句柄（T45 S3b）
        let defs: Vec<mlircontext::Ty> = {
            let ctx = e.rw.ssa().ctx();
            defs.iter().map(|t| t).copied().collect()
        };
        let blob = aarch64::AsmBlob { code: aarch64::AsmBlob::code_attr(ctx, &code), implicit: given.iter().map(|&(_, x)| x).collect(), defs, ..Default::default() };
        let b = e.rw.create(&blob, op);
        let results = e.rw.ssa().op(b).results().to_vec();
        let mut vals = Vec::with_capacity(outs.len());
        for (&phys, c) in results.iter().zip(classes) {
            vals.push(match c {
                Class::X(1) => e.and_imm(phys, 1),
                Class::X(_) => e.mv_to(ctx, phys, XV),
                Class::F32 | Class::F64 | Class::V { .. } => e.fmv_to(phys, Fpr { size: c.fp_reg().expect("浮点"), num: None }),
            });
        }
        Cast::replace(e.rw, op, &vals);
        true
    }
}

/// 浮点 / 向量值所在寄存器的大小（取它的类型；不是浮点寄存器时按 `d`）
fn fp_size(ctx: &Context, e: &Emit<'_, '_, '_>, x: ValueId) -> mlirformat::dialects::aarch64::FpSize {
    Fpr::from_type(ctx, e.rw.ssa().value(x).ty()).map_or(mlirformat::dialects::aarch64::FpSize::D, |f| f.size)
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(InlineAsm);
}
