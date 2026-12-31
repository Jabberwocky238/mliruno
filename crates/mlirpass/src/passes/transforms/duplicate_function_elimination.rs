//! `DuplicateFunctionElimination`（`duplicate-function-elimination`）：函数体等价的 `func.func` 只留第一个，
//! 对其余的引用改指它，然后删掉（上游 `DuplicateFunctionElimination.cpp`）。
//!
//! - 等价：都不是声明；除符号名外的性质（类型、可见性、参数 / 结果属性、`no_inline`）与可丢弃属性相同；函数体
//!   结构等价（同 `OperationEquivalence::isRegionEquivalentTo`，忽略位置）：op 名、性质、属性、结果类型、块参数类型
//!   逐个相同，操作数按对应关系相同，可交换的 op 操作数不计顺序。
//! - 引用改名按 op 登记：`func.call` 的 `callee`、`func.constant` 的值。别的 op 引用了要删的函数时报错（不悄悄漏改）。

use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use crate::consts::CtxBuild;
use mlircontext::{Attr, AttrData, Context, OpId};
use mlirformat::dialects::func;
use mlircontext::StaticSingleAssignment;

use crate::analysis::RegionEquivalence;
use crate::{Pass, PassError, PassRewriter};

/// `duplicate-function-elimination`
#[derive(Default)]
pub struct DuplicateFunctionElimination;

impl DuplicateFunctionElimination {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for DuplicateFunctionElimination {
    fn name(&self) -> &str {
        "duplicate-function-elimination"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let ssa = rw.ssa();
        let funcs: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        // 每个函数的代表（第一个与它等价的）；（被删的，代表的名字）
        let mut reps: Vec<OpId> = Vec::new();
        let mut erase: Vec<(OpId, String, String)> = Vec::new();
        for &f in &funcs {
            match reps.iter().find(|&&r| equal_funcs(rw.ctx(), ssa, r, f)) {
                Some(&r) => {
                    let name = |o: OpId| ssa.op(o).get::<func::FuncOp>().map(|x| x.sym_name).unwrap_or_default();
                    erase.push((f, name(f), name(r)));
                }
                None => reps.push(f),
            }
        }
        if erase.is_empty() {
            return Ok(());
        }
        let renames: Vec<(&str, &str)> = erase.iter().map(|(_, a, b)| (a.as_str(), b.as_str())).collect();
        for o in rw.ssa().op(root).preorder().collect::<Vec<_>>() {
            rename_uses(rw, o, &renames).map_err(|e| PassError::new(Pass::<E>::name(self), e).at(o))?;
        }
        for (f, _, _) in erase {
            rw.erase(f);
        }
        Ok(())
    }
}

/// `@old` 换成 `@new` 后的符号引用；不是要换的为 `None`
fn renamed(ctx: &Context, a: Attr, renames: &[(&str, &str)]) -> Option<Attr> {
    let AttrData::SymbolRef(path) = ctx.attr_data(a) else { return None };
    let [first] = &path[..] else { return None };
    let (_, new) = renames.iter().find(|(old, _)| ctx.sym_str(*first) == *old)?;
    Some(ctx.symbol_ref(new))
}

/// 属性里有没有引用要删的符号
fn mentions(ctx: &Context, a: Attr, renames: &[(&str, &str)]) -> bool {
    match ctx.attr_data(a) {
        AttrData::SymbolRef(path) => path.first().is_some_and(|f| renames.iter().any(|(old, _)| ctx.sym_str(*f) == *old)),
        AttrData::Array(xs) => xs.iter().any(|x| mentions(ctx, *x, renames)),
        AttrData::Dict(xs) => xs.iter().any(|(_, x)| mentions(ctx, *x, renames)),
        AttrData::Extended { params, .. } => params.iter().any(|x| mentions(ctx, *x, renames)),
        _ => false,
    }
}

/// 改写 `o` 里对要删的函数的引用
fn rename_uses(rw: &mut PassRewriter<'_, '_>, o: OpId, renames: &[(&str, &str)]) -> Result<(), String> {
    let ctx = rw.ctx();
    if let Some(mut c) = rw.ssa().op(o).get::<func::Call>() {
        if let Some(n) = renamed(ctx, c.callee, renames) {
            c.callee = n;
            if !rw.update(o, &c) {
                return Err(String::from("改名后的符号引用写不回去"));
            }
        }
        return Ok(());
    }
    if let Some(mut c) = rw.ssa().op(o).get::<func::Constant>() {
        if let Some(n) = renamed(ctx, c.value, renames) {
            c.value = n;
            if !rw.update(o, &c) {
                return Err(String::from("改名后的符号引用写不回去"));
            }
        }
        return Ok(());
    }
    let data = rw.ssa().op(o).data();
    let used = data.prop_list(ctx).chain(data.attr_list(ctx)).any(|(_, v)| mentions(ctx, v, renames));
    if used {
        return Err(alloc::format!("`{}` 引用了要删的重复函数，但它的符号引用改名没有登记", ctx.sym_str(data.name())));
    }
    Ok(())
}

/// 上游 `DuplicateFuncOpEquivalenceInfo::isEqual`
fn equal_funcs(ctx: &Context, ssa: &StaticSingleAssignment<'_>, l: OpId, r: OpId) -> bool {
    let (Some(a), Some(b)) = (ssa.op(l).get::<func::FuncOp>(), ssa.op(r).get::<func::FuncOp>()) else { return false };
    let empty = |f: &func::FuncOp| ssa.region(f.body).blocks().is_empty();
    if empty(&a) || empty(&b) {
        return false;
    }
    if a.function_type != b.function_type || a.sym_visibility != b.sym_visibility || a.arg_attrs != b.arg_attrs || a.res_attrs != b.res_attrs || a.no_inline != b.no_inline {
        return false;
    }
    if ssa.op(l).data().attrs() != ssa.op(r).data().attrs() {
        return false;
    }
    RegionEquivalence::new(ctx, ssa).regions(a.body, b.body)
}
