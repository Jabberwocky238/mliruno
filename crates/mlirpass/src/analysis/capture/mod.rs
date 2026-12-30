//! 指针参数会不会被捕获 [`ParamCapture`]（LLVM `FunctionAttrs` 的 `addArgumentAttrs` 的常用部分）：调用结束后函数还留不留着
//! 这个地址。从已标的出发反复推到不变（被调的先推出来，调用方下一轮接上；互相递归的保守算捕获）。

use alloc::string::String;
use alloc::vec::Vec;
use std::collections::HashMap;

use mlircontext::{Attr, AttrData, OpId, ValueId, Context};
use mlirformat::dialects::llvm;
use mlircontext::StaticSingleAssignment;

use crate::layout::is_llvm_ptr;

/// 推到不变的轮数上限（调用链每深一层多一轮）
const MAX_ROUNDS: usize = 8;

/// 沿派生地址看用处的步数上限
const MAX_USES: usize = 256;

/// 各函数的哪些参数不被捕获
pub(crate) struct ParamCapture {
    /// 函数名 → 各参数是不是不被捕获
    pub(crate) known: HashMap<String, Vec<bool>>,
    /// 这次新推出来的：（函数，第几个参数）
    pub(crate) proven: Vec<(OpId, usize)>,
}

impl ParamCapture {
    /// `funcs`：有函数体的函数（op，名字，入口块参数）；`known`：各函数已经标了的
    pub(crate) fn solve(ssa: &StaticSingleAssignment<'_>, funcs: &[(OpId, String, Vec<ValueId>)], mut known: HashMap<String, Vec<bool>>) -> Self {
        let ctx = ssa.ctx();
        let is_ptr = |ssa: &StaticSingleAssignment<'_>, v: ValueId| is_llvm_ptr(ctx, ssa.value(v).ty());
        let mut changed_any = Vec::new();
        for _ in 0..MAX_ROUNDS {
            let mut changed = false;
            for (o, name, args) in funcs {
                for (i, &a) in args.iter().enumerate() {
                    if known[name].get(i).copied().unwrap_or(true) || !is_ptr(ssa, a) {
                        continue;
                    }
                    if !captured(ssa, a, &known) {
                        known.get_mut(name).expect("登记过")[i] = true;
                        changed_any.push((*o, i));
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        Self { known, proven: changed_any }
    }
}

/// 符号引用属性的名字（`@f`）
pub(crate) fn symbol_ref_name(ctx: &Context, a: Attr) -> Option<String> {
    match ctx.attr_data(a) {
        AttrData::SymbolRef(p) => p.first().map(|s| String::from(ctx.sym_str(*s).trim_start_matches('@'))),
        AttrData::Str { text: lit, .. } => Some(String::from(ctx.sym_str(*lit))),
        _ => None,
    }
}

/// `v` 的地址在函数里被捕获了（见模块注释）；`known` 查被调函数的参数
fn captured(ssa: &StaticSingleAssignment<'_>, v: ValueId, known: &HashMap<String, Vec<bool>>) -> bool {
    let ctx = ssa.ctx();
    let mut work = alloc::vec![v];
    let mut seen = 0usize;
    while let Some(p) = work.pop() {
        for u in ssa.value(p).uses() {
            seen += 1;
            if seen > MAX_USES {
                return true;
            }
            let op = ssa.op(u.op);
            if let Some(addr) = llvm::LoadOp::addr_of(ssa, u.op) {
                if addr == p {
                    continue;
                }
                return true;
            }
            if let Some(addr) = llvm::StoreOp::addr_of(ssa, u.op) {
                if addr == p && llvm::StoreOp::value_of(ssa, u.op) != Some(p) {
                    continue;
                }
                return true;
            }
            if let Some(base) = llvm::GEPOp::base_of(ssa, u.op) {
                if base == p {
                    work.push(op.results()[0]);
                    continue;
                }
                return true;
            }
            if op.is::<llvm::ICmpOp>() {
                continue;
            }
            let name = op.name();
            if ["llvm.intr.memcpy", "llvm.intr.memmove", "llvm.intr.memset", "llvm.intr.lifetime.start", "llvm.intr.lifetime.end"].contains(&name) {
                continue;
            }
            if let Some(args) = llvm::CallOp::callee_operands_of(ssa, u.op) {
                let Some(callee) = llvm::CallOp::callee_of(ssa, u.op).and_then(|a| symbol_ref_name(ctx, a)) else { return true };
                let Some(flags) = known.get(&callee) else { return true };
                let ok = args.iter().enumerate().filter(|&(_, &x)| x == p).all(|(i, _)| flags.get(i).copied().unwrap_or(false));
                if ok && args.contains(&p) {
                    continue;
                }
                return true;
            }
            return true;
        }
    }
    false
}
