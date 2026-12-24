//! `DuplicateFunctionElimination`（`duplicate-function-elimination`）：函数体等价的 `func.func` 只留第一个，
//! 对其余的引用改指它，然后删掉（上游 `DuplicateFunctionElimination.cpp`）。
//!
//! - 等价：都不是声明；除符号名外的性质（类型、可见性、参数 / 结果属性、`no_inline`）与可丢弃属性相同；函数体
//!   结构等价（同 `OperationEquivalence::isRegionEquivalentTo`，忽略位置）：op 名、性质、属性、结果类型、块参数类型
//!   逐个相同，操作数按对应关系相同，可交换的 op 操作数不计顺序。
//! - 引用改名按 op 登记：`func.call` 的 `callee`、`func.constant` 的值。别的 op 引用了要删的函数时报错（不悄悄漏改）。

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attribute, BlockId, Context, IdMap, OpId, Str, Traits, ValueId};
use mlirformat::dialects::func;
use mlirformat::SsaCfg;

use crate::{Pass, PassCx, PassError};

/// `duplicate-function-elimination`
#[derive(Default)]
pub struct DuplicateFunctionElimination;

impl DuplicateFunctionElimination {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for DuplicateFunctionElimination {
    fn name(&self) -> &str {
        "duplicate-function-elimination"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        // 每个函数的代表（第一个与它等价的）；（被删的，代表的名字）
        let mut reps: Vec<OpId> = Vec::new();
        let mut erase: Vec<(OpId, String, String)> = Vec::new();
        for &f in &funcs {
            match reps.iter().find(|&&r| equal_funcs(cx.ctx(), ssa, r, f)) {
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
        for o in ssa.op(root).preorder().collect::<Vec<_>>() {
            rename_uses(ssa, o, &renames).map_err(|e| PassError::new(self.name(), e).at(o))?;
        }
        for (f, _, _) in erase {
            ssa.op_mut(f).erase();
        }
        Ok(())
    }
}

/// `@old` 换成 `@new` 后的符号引用；不是要换的为 `None`
fn renamed(a: &Attribute<'_>, renames: &[(&str, &str)]) -> Option<Attribute<'static>> {
    let Attribute::SymbolRef(path) = a else { return None };
    let [first] = &path[..] else { return None };
    let (_, new) = renames.iter().find(|(old, _)| **first == **old)?;
    Some(Attribute::SymbolRef(alloc::vec![Str::from(String::from(*new))]))
}

/// 属性里有没有引用要删的符号
fn mentions(a: &Attribute<'_>, renames: &[(&str, &str)]) -> bool {
    match a {
        Attribute::SymbolRef(path) => path.first().is_some_and(|f| renames.iter().any(|(old, _)| **f == **old)),
        Attribute::Array(xs) => xs.iter().any(|x| mentions(x, renames)),
        Attribute::Dict(xs) => xs.iter().filter_map(|n| n.value.as_ref()).any(|x| mentions(x, renames)),
        Attribute::Extended { ext, .. } => ext.params.iter().any(|x| mentions(x, renames)),
        _ => false,
    }
}

/// 改写 `o` 里对要删的函数的引用
fn rename_uses(ssa: &mut SsaCfg<'_>, o: OpId, renames: &[(&str, &str)]) -> Result<(), String> {
    if let Some(mut c) = ssa.op(o).get::<func::Call>() {
        if let Some(n) = renamed(&c.callee, renames) {
            c.callee = n;
            ssa.op_mut(o).update(&c).map_err(|e| alloc::format!("{e:?}"))?;
        }
        return Ok(());
    }
    if let Some(mut c) = ssa.op(o).get::<func::Constant>() {
        if let Some(n) = renamed(&c.value, renames) {
            c.value = n;
            ssa.op_mut(o).update(&c).map_err(|e| alloc::format!("{e:?}"))?;
        }
        return Ok(());
    }
    let data = ssa.op(o).data();
    let used = data.prop_list(ssa.interners()).chain(data.attr_list(ssa.interners())).any(|(_, v)| mentions(v, renames));
    if used {
        return Err(alloc::format!("`{}` 引用了要删的重复函数，但它的符号引用改名没有登记", data.name()));
    }
    Ok(())
}

/// 上游 `DuplicateFuncOpEquivalenceInfo::isEqual`
fn equal_funcs(ctx: &Context, ssa: &SsaCfg<'_>, l: OpId, r: OpId) -> bool {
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
    Equiv { ctx, ssa, values: IdMap::default(), blocks: IdMap::default() }.regions(a.body, b.body)
}

/// 结构等价的比较，记着左右值、块的对应
struct Equiv<'r, 'a> {
    ctx: &'r Context,
    ssa: &'r SsaCfg<'a>,
    values: IdMap<ValueId, ValueId>,
    blocks: IdMap<BlockId, BlockId>,
}

impl Equiv<'_, '_> {
    fn regions(&mut self, l: mlircontext::RegionId, r: mlircontext::RegionId) -> bool {
        let (lb, rb) = (self.ssa.region(l).blocks().to_vec(), self.ssa.region(r).blocks().to_vec());
        if lb.len() != rb.len() {
            return false;
        }
        // 先对上块与块参数（后继可能指向后面的块）
        for (&x, &y) in lb.iter().zip(&rb) {
            let (xa, ya) = (self.ssa.block(x).args(), self.ssa.block(y).args());
            if xa.len() != ya.len() || xa.iter().zip(ya).any(|(&p, &q)| self.ssa.value(p).ty_id() != self.ssa.value(q).ty_id()) {
                return false;
            }
            self.blocks.insert(x, y);
            for (&p, &q) in xa.iter().zip(ya) {
                self.values.insert(p, q);
            }
        }
        for (&x, &y) in lb.iter().zip(&rb) {
            let (xo, yo): (Vec<OpId>, Vec<OpId>) = (self.ssa.block(x).ops().collect(), self.ssa.block(y).ops().collect());
            if xo.len() != yo.len() || !xo.iter().zip(&yo).all(|(&p, &q)| self.ops(p, q)) {
                return false;
            }
        }
        true
    }

    fn ops(&mut self, l: OpId, r: OpId) -> bool {
        let (a, b) = (self.ssa.op(l).data(), self.ssa.op(r).data());
        if a.name() != b.name() || !a.same_attrs(b) {
            return false;
        }
        let (lr, rr) = (self.ssa.op(l).results(), self.ssa.op(r).results());
        if lr.len() != rr.len() || lr.iter().zip(rr).any(|(&p, &q)| self.ssa.value(p).ty_id() != self.ssa.value(q).ty_id()) {
            return false;
        }
        let (lo, ro) = (self.ssa.op(l).operands(), self.ssa.op(r).operands());
        if lo.len() != ro.len() {
            return false;
        }
        let mut mapped: Vec<ValueId> = lo.iter().map(|v| self.values.get(v).copied().unwrap_or(*v)).collect();
        let mut rhs: Vec<ValueId> = ro.to_vec();
        if self.ctx.has_trait(a, Traits::IS_COMMUTATIVE) {
            mapped.sort();
            rhs.sort();
        }
        if mapped != rhs {
            return false;
        }
        let (ls, rs) = (self.ssa.op(l).successors(), self.ssa.op(r).successors());
        if ls.len() != rs.len() || ls.iter().zip(rs).any(|(p, q)| self.blocks.get(p) != Some(q)) {
            return false;
        }
        let (lg, rg) = (self.ssa.op(l).regions().to_vec(), self.ssa.op(r).regions().to_vec());
        if lg.len() != rg.len() || !lg.iter().zip(&rg).all(|(&p, &q)| self.regions(p, q)) {
            return false;
        }
        for (&p, &q) in lr.iter().zip(rr) {
            self.values.insert(p, q);
        }
        true
    }
}
