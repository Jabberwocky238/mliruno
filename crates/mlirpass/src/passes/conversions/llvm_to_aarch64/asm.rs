//! `llvm.inline_asm` 的选指令规则。不是 pass。
//!
//! 约定（rustc 后端照此生成）：模板里的操作数已换成具体的物理寄存器名；约束是逗号分隔的列表，
//! `={reg}` 依次是各结果所在的寄存器，`{reg}` 依次是各操作数要放进的寄存器，`~{reg}` 是另外改写的寄存器（只作记号）。
//!
//! 做法（同 LLVM：内联汇编对编译器不透明，集成汇编器出字节）：数字本地标签改名后，模板整段读入、编成机器码
//! （[`Rewriter::assemble_asm`]，段内标签与跳转在段内解析），换成一个 [`aarch64::AsmBlob`]：各操作数拷进约束给的物理寄存器作它的读，
//! 写是约束给的输出、段内另外写到的寄存器（clobber）与标志 NZCV；输出按值的约定拷回虚拟寄存器（`i1` 取最低位）。
//! 物理寄存器的值是寄存器分配的固定约束，所以与周围代码的冲突由寄存器分配处理；`svc` 的读写也就是约束给的这些。
//! 不支持：模板读了约束没给的寄存器、引用段外符号、`i128` / 向量以外放不进一个寄存器的操作数。

use crate::behaviors::IselExp;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::aarch64::{self, DataReg, FpSize, Fpr, Gpr, Nzcv};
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

/// 模板里的数字本地标签（`2:`，引用 `2b` 往回找最近的、`2f` 往后找最近的）改成段内唯一的名字 `Lasm<n>_<k>`，
/// 并去掉汇编器指示 `.arch_extension`（读入按方言注册的指令认，扩展无需开）
fn local_labels(src: &str) -> Option<String> {
    let lines: Vec<&str> = src.lines().collect();
    // 各行开头的数字标签定义：（行号，标签号，冒号后的余下部分）
    let mut defs: Vec<(usize, &str)> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        let n = t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if n > 0 && t[n..].starts_with(':') {
            defs.push((i, &t[..n]));
        }
    }
    let name = |k: usize| alloc::format!("Lasm{}_{k}", defs[k].1);
    let mut out = String::with_capacity(src.len() + 16);
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        if t.starts_with(".arch_extension") {
            continue;
        }
        let mut body = t;
        if let Some(k) = defs.iter().position(|&(j, _)| j == i) {
            out.push_str(&name(k));
            out.push_str(":\n");
            body = t[defs[k].1.len() + 1..].trim_start();
        }
        // 引用：整词 `<数字>b` / `<数字>f`
        let mut line = String::with_capacity(body.len());
        let mut rest = body;
        while !rest.is_empty() {
            let w = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.').len();
            if w == 0 {
                let c = rest.chars().next()?;
                line.push(c);
                rest = &rest[c.len_utf8()..];
                continue;
            }
            let word = &rest[..w];
            rest = &rest[w..];
            let digits = word.len() - word.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let dir = word[digits..].chars().next();
            if digits > 0 && digits + 1 == word.len() && matches!(dir, Some('b' | 'f')) {
                let n = &word[..digits];
                let k = if dir == Some('b') {
                    defs.iter().rposition(|&(j, d)| j <= i && d == n)?
                } else {
                    defs.iter().position(|&(j, d)| j > i && d == n)?
                };
                line.push_str(&name(k));
            } else {
                line.push_str(word);
            }
        }
        out.push_str(&line);
        out.push('\n');
    }
    Some(out)
}

struct InlineAsm {
    x: IselExp,
}

impl<'a> Rule<'a> for InlineAsm {
    type Root = llvm::InlineAsmOp;

    fn rewrite(&self, r: &llvm::InlineAsmOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(src), Some(cons)) = (text(&r.asm_string), text(&r.constraints)) else { return false };
        let Some((outs, ins)) = constraints(&cons) else { return false };
        if ins.len() != r.operands.len() || outs.len() != r.res.len() {
            return false;
        }
        let Some(classes) = r.res.iter().map(|&t| Class::of(rw.ssa().interners().legacy_type(t))).collect::<Option<Vec<_>>>() else { return false };
        let Some(src) = local_labels(&src) else { return false };
        // 整段编码：读不通、引用段外符号就不转换（留给"没能转换"报错）
        let Ok((code, live_in, written)) = rw.assemble_asm("aarch64", &src) else { return false };
        let mut e = Emit::new(rw, op, self.x);
        // 操作数拷进各自的物理寄存器
        let mut given: Vec<((bool, u8), ValueId)> = Vec::with_capacity(ins.len());
        for (&k, &v) in ins.iter().zip(&r.operands) {
            let Some(x) = e.get(v) else { return false };
            let ty: DataReg = if k.0 { DataReg::Fpr(Fpr { size: fp_size(&e, x), num: Some(k.1) }) } else { DataReg::Gpr(Gpr { wide: true, num: Some(k.1) }) };
            given.push((k, copy_in(&mut e, x, ty)));
        }
        // 段内先读后写的寄存器都要由约束给出（零寄存器不算）
        for t in &live_in {
            let Ok(reg) = DataReg::try_from(t) else { return false };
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
        let mut defs: Vec<Type<'static>> = Vec::with_capacity(outs.len() + written.len() + 1);
        for (&(f, n), c) in outs.iter().zip(&classes) {
            defs.push(if f { Fpr { size: c.fp_reg().unwrap_or(FpSize::Q), num: Some(n) }.into() } else { Gpr { wide: true, num: Some(n) }.into() });
        }
        let mut seen: Vec<(bool, u8)> = outs.clone();
        for t in &written {
            let Some(k) = DataReg::try_from(t).ok().and_then(key) else { continue };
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
            let itn = e.rw.ssa().interners();
            defs.iter().map(|t| itn.legacy_ty(t)).collect()
        };
        let blob = aarch64::AsmBlob { code: aarch64::AsmBlob::code_of(&code), implicit: given.iter().map(|&(_, x)| x).collect(), defs, ..Default::default() };
        let b = e.rw.create(&blob, op);
        let results = e.rw.ssa().op(b).results().to_vec();
        let mut vals = Vec::with_capacity(outs.len());
        for (&phys, c) in results.iter().zip(classes) {
            vals.push(match c {
                Class::X(1) => e.and_imm(phys, 1),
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

pub(super) fn register(t: &mut RuleTable, x: IselExp) {
    t.add(InlineAsm { x });
}
