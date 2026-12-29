//! 规则导出（查错 / 形式化用，默认关）：建 `Canonicalize` 时环境变量 `MLIRUNO_EXPORT_RULES=<文件>` 设着的话，驱动每成功应用一条改写规则，
//! 往文件追加一行 JSON：规则的类型名、改写前以根 op 的结果为根的表达式、改写后顶替它的表达式。
//!
//! - 表达式只沿 llvm 方言里没有 region / 后继的单结果 op 往下展开；其余的值（块参数、读内存、调用 …）是叶子，按值编号区分。
//! - 改写前展开 [`SRC_DEPTH`] 层；改写后遇到改写前的叶子就停（同一个值两边是同一个变量），新建的 op 展开到 [`TGT_DEPTH`] 层。
//! - 叶子另带标记：`cut`（只因层数到了才停）、`phi`（非入口块的块参数）。检查的一方据此把证不出的归为待定，不算规则错。
//! - 只管单结果的根；根被删而没有顶替它的值（死代码）不导出。
//! - 每条记录一次 `write`（`O_APPEND`），不加锁。
//!
//! 记录由 `scripts/verify/rules2lean.mjs` 转成 Lean 定理（目标精化源）并检查。

use mlirformat::Printer;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;
use std::io::Write as _;

use mlircontext::{OpId, ValueId};
use mlircontext::{Def, StaticSingleAssignment};

/// 改写前往下展开的层数
const SRC_DEPTH: u32 = 8;
/// 改写后新建的 op 往下展开的层数
const TGT_DEPTH: u32 = 12;

/// 导出写到哪：环境变量 `MLIRUNO_EXPORT_RULES` 设了时打开那个文件（追加）。建 pass 时调一次，文件由 pass 持有
/// （诊断类开关，SPEC 第 3 节；不用全局变量）
pub(crate) fn sink() -> Option<std::fs::File> {
    let path = std::env::var_os("MLIRUNO_EXPORT_RULES")?;
    std::fs::OpenOptions::new().create(true).append(true).open(path).ok()
}

/// 改写前记下的东西
pub(crate) struct Before {
    result: ValueId,
    src: String,
    leaves: Vec<ValueId>,
}

fn quote(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// 值 `v` 的表达式写进 `out`。`stop` 为 `None` 时是改写前：叶子记进 `leaves`；为 `Some` 时是改写后：其中的值一律当叶子
fn term(ssa: &StaticSingleAssignment<'_>, v: ValueId, depth: u32, stop: Option<&[ValueId]>, leaves: &mut Vec<ValueId>, out: &mut String) {
    let ctx = ssa.ctx();
    let val = ssa.value(v);
    // 能展开的定义：llvm 方言里没有 region / 后继的单结果 op
    let open = val.defining_op().filter(|&d| {
        let o = ssa.op(d);
        !stop.is_some_and(|s| s.contains(&v)) && o.dialect() == "llvm" && o.results().len() == 1 && o.regions().is_empty() && o.successors().is_empty()
    });
    // 到了层数也照样展开没有操作数的（常量）：它不是变量
    let def = open.filter(|&d| depth > 0 || ssa.op(d).operands().is_empty());
    let Some(d) = def else {
        if stop.is_none() && !leaves.contains(&v) {
            leaves.push(v);
        }
        out.push_str("{");
        if open.is_some() {
            // 只是层数到了：检查的一方据此知道"证不出"可能只是看得不够深
            out.push_str("\"cut\":true,");
        }
        // 非入口块的块参数：规则可能用了各入边送进来的值的性质（已知位、不为 0 …），片段里看不到
        if let Def::Arg(blk, _) = val.def()
            && ssa.block(blk).index() != 0
        {
            out.push_str("\"phi\":true,");
        }
        out.push_str("\"v\":");
        quote(out, &alloc::format!("{v:?}"));
        out.push_str(",\"ty\":");
        quote(out, &alloc::format!("{}", Printer::type_text(ctx, val.ty())));
        out.push('}');
        return;
    };
    let o = ssa.op(d);
    out.push_str("{\"op\":");
    quote(out, o.name());
    out.push_str(",\"ty\":");
    quote(out, &alloc::format!("{}", Printer::type_text(ctx, val.ty())));
    out.push_str(",\"props\":{");
    for (i, (name, attr)) in o.data().prop_list(ssa.ctx()).enumerate() {
        if i > 0 {
            out.push(',');
        }
        quote(out, name);
        out.push(':');
        quote(out, &alloc::format!("{attr}", attr = Printer::attr_text(ctx, attr)));
    }
    out.push_str("},\"args\":[");
    for (i, &a) in o.operands().iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        term(ssa, a, depth.saturating_sub(1), stop, leaves, out);
    }
    out.push_str("]}");
}

/// 改写前：记下根 `op` 的表达式。根不是单结果的不导出
pub(crate) fn before(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Before> {
    let &[result] = ssa.op(op).results() else { return None };
    let mut src = String::new();
    let mut leaves = Vec::new();
    term(ssa, result, SRC_DEPTH, None, &mut leaves, &mut src);
    Some(Before { result, src, leaves })
}

/// 改写后：`rule` 是生效的规则，`replaced` 是这次改写里"旧值的使用全部改成新值"的记录（先后次序），`alive`：根 op 还在
pub(crate) fn after(mut file: &std::fs::File, ssa: &StaticSingleAssignment<'_>, b: Before, rule: &str, replaced: &[(ValueId, ValueId)], alive: bool) {
    let mut v = b.result;
    let mut moved = false;
    for &(old, new) in replaced {
        if old == v {
            v = new;
            moved = true;
        }
    }
    if !moved && !alive {
        return;
    }
    let mut line = String::from("{\"rule\":");
    quote(&mut line, rule);
    line.push_str(",\"src\":");
    line.push_str(&b.src);
    line.push_str(",\"tgt\":");
    // 顶替的值就是改写前的某个叶子时照样当叶子；否则从它往下展开，碰到改写前的叶子停
    term(ssa, v, TGT_DEPTH, Some(&b.leaves), &mut Vec::new(), &mut line);
    line.push_str("}\n");
    let _ = file.write_all(line.as_bytes());
}
