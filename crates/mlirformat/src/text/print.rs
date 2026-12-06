//! 把 [`SSACFG`] 打印成 IR 文字（通用格式），与 `mlir-opt --mlir-print-op-generic` 逐字节一致。
//!
//! 只操作通用的 [`Operation`](mlircontext::Operation)。值与块的命名照 MLIR 的 `SSANameState`
//! （借鉴旧 mliruno mlirformat 的 `Canon`）：通用格式下计数器一路递增，不在隔离 region 处重置；
//! region 用栈处理，后压入的先编号。

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use mlircontext::{BlockId, OpId, RegionId, Sep, ValueId};

use crate::SSACFG;

/// 把整个 IR 打印成通用格式。
pub fn print(ssa: &SSACFG<'_>) -> String {
    let names = Names::new(ssa);
    let mut p = Printer { ssa, names: &names, out: String::new(), indent: 0 };
    for (name, value) in ssa.aliases() {
        let _ = writeln!(p.out, "{name} = {value}");
    }
    for o in ssa.block_ops(ssa.top()) {
        p.op(o);
    }
    for r in ssa.resources() {
        if r.dialect.is_empty() && r.key.is_empty() {
            let _ = write!(p.out, "\n{{-#{}#-}}\n", r.value);
        }
    }
    p.out
}

/// 值与块的名字（MLIR 的 `SSANameState`，通用格式）
struct Names {
    /// 每个值的名字（不含 `%`），以及它在结果组中的位置（`%x#1`）
    values: BTreeMap<ValueId, (String, Option<u32>)>,
    /// op 的结果组：按第一个结果索引，名字与个数
    groups: BTreeMap<ValueId, (String, u32)>,
    labels: BTreeMap<BlockId, String>,
    /// 块的前驱注释：`  // pred: ^bb0`
    preds: BTreeMap<BlockId, String>,
    next_value: u32,
    next_arg: u32,
}

impl Names {
    fn new(ssa: &SSACFG<'_>) -> Self {
        let mut n = Names { values: BTreeMap::new(), groups: BTreeMap::new(), labels: BTreeMap::new(), preds: BTreeMap::new(), next_value: 0, next_arg: 0 };
        let top = ssa.block_ops(ssa.top()).collect::<Vec<_>>();
        // 顶层：只有一个 op 时它就是打印的根（通常是 builtin.module）；否则视为隐式模块的一个 region
        let mut stack: Vec<RegionId> = Vec::new();
        let mut first: Vec<OpId> = Vec::new();
        if let [op] = top.as_slice() {
            n.op(ssa, *op);
            stack.extend(ssa.regions(*op).iter().copied());
        } else {
            for &op in &top {
                n.op(ssa, op);
                first.push(op);
            }
            for &op in &first {
                stack.extend(ssa.regions(op).iter().copied());
            }
        }
        while let Some(r) = stack.pop() {
            let ops = n.region(ssa, r);
            for op in ops {
                stack.extend(ssa.regions(op).iter().copied());
            }
        }
        n
    }

    /// 给 `r` 的块、块参数、op 结果编号；返回其中的 op，供处理它们的 region
    fn region(&mut self, ssa: &SSACFG<'_>, r: RegionId) -> Vec<OpId> {
        let blocks = ssa.blocks(r);
        let mut preds: BTreeMap<BlockId, Vec<usize>> = BTreeMap::new();
        let mut ops = Vec::new();
        for (k, b) in blocks.iter().enumerate() {
            self.labels.insert(*b, format!("bb{k}"));
            for a in ssa.args(*b) {
                let name = if k == 0 {
                    let name = format!("arg{}", self.next_arg);
                    self.next_arg += 1;
                    name
                } else {
                    self.number()
                };
                self.values.insert(*a, (name, None));
            }
            for op in ssa.block_ops(*b) {
                self.op(ssa, op);
                for s in ssa.successors(op) {
                    preds.entry(*s).or_default().push(k);
                }
                ops.push(op);
            }
        }
        for (k, b) in blocks.iter().enumerate() {
            let mut from = preds.remove(b).unwrap_or_default();
            from.sort_unstable();
            let text = match from.as_slice() {
                [] if k == 0 => String::new(),
                [] => String::from("  // no predecessors"),
                [p] => format!("  // pred: ^bb{p}"),
                many => format!("  // {} preds: {}", many.len(), many.iter().map(|p| format!("^bb{p}")).collect::<Vec<_>>().join(", ")),
            };
            self.preds.insert(*b, text);
        }
        ops
    }

    /// 给 `op` 的结果编号：通用格式下所有结果为一组 `%n`（多个时 `%n#k`）
    fn op(&mut self, ssa: &SSACFG<'_>, op: OpId) {
        let results = ssa.results(op);
        if results.is_empty() {
            return;
        }
        let head = self.number();
        let many = results.len() > 1;
        for (k, v) in results.iter().enumerate() {
            self.values.insert(*v, (head.clone(), many.then_some(k as u32)));
        }
        self.groups.insert(results[0], (head, results.len() as u32));
    }

    fn number(&mut self) -> String {
        let n = self.next_value;
        self.next_value += 1;
        format!("{n}")
    }

    fn value(&self, v: ValueId) -> String {
        match self.values.get(&v) {
            Some((name, Some(k))) => format!("%{name}#{k}"),
            Some((name, None)) => format!("%{name}"),
            None => String::from("%<<UNKNOWN SSA VALUE>>"),
        }
    }

    fn label(&self, b: BlockId) -> &str {
        self.labels.get(&b).map_or("INVALIDBLOCK", |s| s)
    }
}

struct Printer<'p, 'a> {
    ssa: &'p SSACFG<'a>,
    names: &'p Names,
    out: String,
    indent: usize,
}

impl Printer<'_, '_> {
    fn pad(&mut self) {
        for _ in 0..self.indent {
            self.out.push(' ');
        }
    }

    fn op(&mut self, op: OpId) {
        let ssa = self.ssa;
        let o = ssa.op(op);
        self.pad();
        if let Some(first) = o.results().first()
            && let Some((name, count)) = self.names.groups.get(first)
        {
            let _ = write!(self.out, "%{name}");
            if *count > 1 {
                let _ = write!(self.out, ":{count}");
            }
            self.out.push_str(" = ");
        }
        let _ = write!(self.out, "\"{}\"(", o.name());
        let operands: Vec<String> = o.operands().iter().map(|v| self.names.value(*v)).collect();
        self.out.push_str(&operands.join(", "));
        self.out.push(')');
        if !o.successors().is_empty() {
            let succ: Vec<String> = o.successors().iter().map(|b| format!("^{}", self.names.label(*b))).collect();
            let _ = write!(self.out, "[{}]", succ.join(", "));
        }
        if let Some(props) = o.props() {
            let _ = write!(self.out, " <{props}>");
        }
        if !o.regions().is_empty() {
            self.out.push_str(" (");
            for (i, r) in o.regions().iter().enumerate() {
                if i > 0 {
                    self.out.push_str(", ");
                }
                self.region(*r);
            }
            self.out.push(')');
        }
        if !o.attrs().is_empty() {
            let _ = write!(self.out, " {{{}}}", Sep(o.attrs(), ", "));
        }
        let inputs: Vec<_> = o.operands().iter().map(|v| ssa.value_type(*v).clone()).collect();
        let results: Vec<_> = o.results().iter().map(|v| ssa.value_type(*v).clone()).collect();
        let _ = write!(self.out, " : {}", mlircontext::Signature(&inputs, &results));
        if let Some(loc) = o.loc() {
            let _ = write!(self.out, " loc({loc})");
        }
        self.out.push('\n');
    }

    fn region(&mut self, r: RegionId) {
        let ssa = self.ssa;
        self.out.push_str("{\n");
        self.indent += 2;
        for (k, b) in ssa.blocks(r).iter().enumerate() {
            let args = ssa.args(*b);
            if k > 0 || !args.is_empty() || ssa.block_len(*b) == 0 {
                self.indent -= 2;
                self.pad();
                self.indent += 2;
                let _ = write!(self.out, "^{}", self.names.label(*b));
                if !args.is_empty() {
                    let parts: Vec<String> = args
                        .iter()
                        .map(|a| {
                            let mut s = format!("{}: {}", self.names.value(*a), ssa.value_type(*a));
                            if let Some(loc) = ssa.value_loc(*a) {
                                let _ = write!(s, " loc({loc})");
                            }
                            s
                        })
                        .collect();
                    let _ = write!(self.out, "({})", parts.join(", "));
                }
                self.out.push(':');
                if let Some(p) = self.names.preds.get(b) {
                    self.out.push_str(p);
                }
                self.out.push('\n');
            }
            for o in ssa.block_ops(*b) {
                self.op(o);
            }
        }
        self.indent -= 2;
        self.pad();
        self.out.push('}');
    }
}
