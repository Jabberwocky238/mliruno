//! `llvm.inline_asm` 的选指令规则。不是 pass。
//!
//! 约定（rustc 后端照此生成）：模板里的操作数已换成具体的物理寄存器名；约束是逗号分隔的列表，
//! `={reg}` 依次是各结果所在的寄存器，`{reg}` 依次是各操作数要放进的寄存器，`~{reg}` 是另外改写的寄存器（只作记号）。
//!
//! 做法：用 aarch64 方言的汇编读入把模板读成指令（[`Rewriter::parse_asm_block`]），先用后定义的寄存器是块参数；
//! 各操作数拷进约束给的物理寄存器、顶替同号的块参数，指令整块挪到原处；结果取块里同号寄存器最后一次的定义
//! （没被改写的取拷进去的值），按值的约定拷回虚拟寄存器（窄整数符号扩展，`i1` 取最低位）。
//! 物理寄存器的值是寄存器分配的固定约束，所以与周围代码的冲突由寄存器分配处理。
//! `svc`（系统调用）不说读写哪些寄存器：按约束补上隐式读写（全部操作数的寄存器读、全部结果的寄存器写），参数不被当成死值、结果取 `svc` 写的。
//! 不支持：模板里有标签或跳转、`i128` / 向量以外放不进一个寄存器的操作数。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::aarch64::{self, DataReg, FpSize, Fpr, Gpr};
use mlirformat::dialects::llvm;

use crate::behaviors::Isel as _;
use super::super::Cast;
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

/// 约束串拆成（结果的寄存器，操作数的寄存器）
fn constraints(s: &str) -> Option<(Vec<(bool, u8)>, Vec<(bool, u8)>)> {
    let (mut outs, mut ins) = (Vec::new(), Vec::new());
    for c in s.split(',').map(str::trim).filter(|c| !c.is_empty()) {
        if c.starts_with('~') {
            continue;
        }
        let (out, rest) = match c.strip_prefix('=') {
            Some(r) => (true, r.trim_start_matches('&')),
            None => (false, c),
        };
        let k = reg_key(rest.strip_prefix('{')?.strip_suffix('}')?)?;
        if out { outs.push(k) } else { ins.push(k) }
    }
    Some((outs, ins))
}

/// MLIR 字符串字面量里的转义：`\n` `\t` `\\` `\"` 与两位十六进制 `\0A`
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(a) if a.is_ascii_hexdigit() => {
                let b = it.next_if(char::is_ascii_hexdigit);
                let v = b.map_or(a.to_digit(16).unwrap_or(0), |b| a.to_digit(16).unwrap_or(0) * 16 + b.to_digit(16).unwrap_or(0));
                out.push(char::from_u32(v).unwrap_or('?'));
            }
            Some(o) => out.push(o),
            None => out.push('\\'),
        }
    }
    out
}

fn text(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::Str { lit, .. } => Some(unescape(lit)),
        _ => None,
    }
}

/// 把 `x` 拷进类型 `ty` 所指的物理寄存器（通用寄存器总按 64 位拷）
fn copy_in(e: &mut Emit<'_, '_, '_>, x: ValueId, r: DataReg) -> ValueId {
    match r {
        DataReg::Gpr(g) => e.mv_to(x, Gpr { wide: true, num: g.num }),
        DataReg::Fpr(f) => e.fmv_to(x, f),
    }
}

struct InlineAsm;

impl<'a> Rule<'a> for InlineAsm {
    type Root = llvm::InlineAsmOp;

    fn rewrite(&self, r: &llvm::InlineAsmOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(src), Some(cons)) = (text(&r.asm_string), text(&r.constraints)) else { return false };
        let Some((outs, ins)) = constraints(&cons) else { return false };
        if ins.len() != r.operands.len() || outs.len() != r.res.len() {
            return false;
        }
        let Some(classes) = r.res.iter().map(Class::of).collect::<Option<Vec<_>>>() else { return false };
        // 先读模板：读不通就不转换（留给"没能转换"报错）
        let Ok(block) = rw.parse_asm_block("aarch64", &src) else { return false };
        let mut e = Emit::new(rw, op);
        // 操作数拷进各自的物理寄存器
        let mut given: Vec<((bool, u8), ValueId)> = Vec::with_capacity(ins.len());
        for (&k, &v) in ins.iter().zip(&r.operands) {
            let Some(x) = e.get(v) else { return false };
            let ty: DataReg = if k.0 { DataReg::Fpr(Fpr { size: fp_size(&e, x), num: Some(k.1) }) } else { DataReg::Gpr(Gpr { wide: true, num: Some(k.1) }) };
            given.push((k, copy_in(&mut e, x, ty)));
        }
        // 块参数：拷进去的同号寄存器；没有给的（模板读了没约束的寄存器）不转换
        let args = e.rw.ssa().block(block).args().to_vec();
        let mut bind = Vec::with_capacity(args.len());
        for a in args {
            let Ok(r) = DataReg::try_from(e.rw.ssa().value(a).ty()) else { return false };
            let Some(k) = key(r) else { return false };
            let Some(&(_, x)) = given.iter().find(|(g, _)| *g == k) else { return false };
            // 同号不同宽（如约束给 x9、模板写 w9）：按模板的类型再拷一次
            let x = if e.rw.ssa().value(x).ty() == e.rw.ssa().value(a).ty() { x } else { copy_in(&mut e, x, r) };
            bind.push(x);
        }
        // 系统调用 `svc`：指令本身不说读写哪些寄存器，按约束补上隐式读（全部操作数所在的物理寄存器）与隐式写（全部结果的寄存器）
        for o in e.rw.ssa().block(block).ops().collect::<Vec<_>>() {
            let Some(sv) = e.rw.ssa().op(o).get::<aarch64::Svc>() else { continue };
            let defs = outs.iter().map(|&(f, n)| if f { Fpr { size: FpSize::D, num: Some(n) }.into() } else { Gpr { wide: true, num: Some(n) }.into() }).collect();
            let full = aarch64::Svc { imm: sv.imm, implicit: given.iter().map(|&(_, x)| x).collect(), defs, ..Default::default() };
            e.rw.create(&full, o);
            e.rw.erase(o);
        }
        // 各寄存器在块里最后一次的定义
        let mut last: Vec<((bool, u8), ValueId)> = given.clone();
        for o in e.rw.ssa().block(block).ops().collect::<Vec<_>>() {
            for &v in e.rw.ssa().op(o).results() {
                if let Some(k) = DataReg::try_from(e.rw.ssa().value(v).ty()).ok().and_then(key) {
                    last.retain(|(g, _)| *g != k);
                    last.push((k, v));
                }
            }
        }
        e.rw.inline_block_before(block, op, &bind);
        let mut vals = Vec::with_capacity(outs.len());
        for (k, c) in outs.iter().zip(classes) {
            let Some(&(_, phys)) = last.iter().rev().find(|(g, _)| g == k) else { return false };
            vals.push(match c {
                Class::X(1) => e.and_imm(phys, 1),
                Class::X(w) if w < 64 && !super::emit::ANYEXT => e.sext(phys, w),
                Class::X(_) => e.mv_to(phys, XV),
                Class::F32 | Class::F64 | Class::V { .. } => e.fmv_to(phys, Fpr { size: c.fp_reg().expect("浮点"), num: None }),
            });
        }
        Cast::replace(e.rw, op, &vals);
        true
    }
}

/// 浮点 / 向量值所在寄存器的大小（取它的类型；不是浮点寄存器时按 `d`）
fn fp_size(e: &Emit<'_, '_, '_>, x: ValueId) -> mlirformat::dialects::aarch64::FpSize {
    Fpr::try_from(e.rw.ssa().value(x).ty()).map_or(mlirformat::dialects::aarch64::FpSize::D, |f| f.size)
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(InlineAsm);
}
