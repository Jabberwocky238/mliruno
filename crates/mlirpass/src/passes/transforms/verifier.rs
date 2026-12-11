//! 全局校验（SPEC 12.13）：跨 op、跨 region 的约束，op 自己的约束不在这里（写在 op 定义的 traits 里）。
//!
//! - 支配：值先定义后使用（MLIR `verifyDominance`）。同一块里定义在前；不同块时定义所在的块支配使用处（使用处先提到
//!   定义所在的 region 里）；用在定义它的 op 自己的 region 里不行；图 region（`HasOnlyGraphRegion`）里同一块不论先后；
//!   不可达的块里的使用不查（同 MLIR）。
//! - 符号引用（MLIR `SymbolUserOpInterface::verifySymbolUses`）：`func.call` 的被调函数存在、实参 / 结果的个数与类型
//!   与签名一致；`memref.get_global` 的全局存在、类型一致；`llvm.call` 的被调函数（函数、别名或 ifunc）存在。
//!
//! 不自动跑：需要时调 [`Verifier::verify`]（uno-opt 的选项、测试、调试某个 pass）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, Context, IdMap, OpId, RegionId, Traits, Type};
use mlirformat::dialects::{func, llvm, memref};
use mlirformat::{Def, SsaCfg, SymbolOp, SymbolTables, Table};

use super::dominance::Dominators;

/// 校验失败：出错的 op 与原因（同 MLIR 的 `emitOpError`，带 `'<op 名>' op ` 前缀）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyError {
    op: OpId,
    message: String,
}

impl VerifyError {
    /// 出错的 op
    pub fn op(&self) -> OpId {
        self.op
    }

    /// 原因
    pub fn message(&self) -> &str {
        &self.message
    }
}

/// 全局校验器
pub struct Verifier {
    symbols: Table<dyn SymbolOp>,
}

impl Default for Verifier {
    fn default() -> Self {
        Self { symbols: Table::symbols() }
    }
}

impl Verifier {
    pub fn new() -> Self {
        Self::default()
    }

    /// 校验 `root` 内部的全部 op（前序），报第一个错误
    pub fn verify(&self, ctx: &Context, ssa: &SsaCfg<'_>, root: OpId) -> Result<(), VerifyError> {
        let mut run = Run { ctx, ssa, symbols: &self.symbols, tables: SymbolTables::new(), position: IdMap::default(), trees: IdMap::default() };
        for op in ssa.op(root).preorder() {
            run.op(op).map_err(|m| VerifyError { op, message: format!("'{}' op {m}", ssa.op(op).name()) })?;
        }
        Ok(())
    }
}

/// 一次校验：缓存 op 在块里的序号、各 region 的支配树与符号表
struct Run<'v, 's, 'a> {
    ctx: &'v Context,
    ssa: &'s SsaCfg<'a>,
    symbols: &'v Table<dyn SymbolOp>,
    tables: SymbolTables,
    /// op 在所在块里的序号（按块第一次用到时整块编号）
    position: IdMap<OpId, u32>,
    /// region 的块与支配树
    trees: IdMap<RegionId, (Vec<BlockId>, Dominators)>,
}

impl Run<'_, '_, '_> {
    fn op(&mut self, op: OpId) -> Result<(), String> {
        let operands = self.ssa.op(op).operands();
        for (i, &v) in operands.iter().enumerate() {
            if !self.dominates(v, op) {
                return Err(format!("operand #{i} does not dominate this use"));
            }
        }
        self.symbol_uses(op)
    }

    /// 值 `v` 支配它在 `user` 上的使用
    fn dominates(&mut self, v: mlircontext::ValueId, user: OpId) -> bool {
        let ssa = self.ssa;
        let (def_block, def_op) = match ssa.value(v).def() {
            Def::Result(d, _) => match ssa.op(d).parent_block() {
                Some(b) => (b, Some(d)),
                None => return false,
            },
            Def::Arg(b, _) => (b, None),
            Def::Forward => return false,
        };
        let Some(region) = ssa.block(def_block).parent() else { return false };
        // 使用处提到定义所在的 region 里
        let Some(user) = core::iter::once(user).chain(ssa.op(user).ancestors()).find(|&o| ssa.op(o).parent_block().and_then(|b| ssa.block(b).parent()) == Some(region)) else {
            return false;
        };
        if Some(user) == def_op {
            return false;
        }
        let Some(user_block) = ssa.op(user).parent_block() else { return false };
        let graph = ssa.region(region).parent().is_some_and(|p| self.ctx.has_trait(ssa.op(p).data(), Traits::HAS_ONLY_GRAPH_REGION));
        if user_block == def_block {
            return match def_op {
                Some(d) if !graph => self.position_of(d) < self.position_of(user),
                _ => true,
            };
        }
        self.block_dominates(region, def_block, user_block)
    }

    fn position_of(&mut self, op: OpId) -> u32 {
        if let Some(&p) = self.position.get(&op) {
            return p;
        }
        let Some(b) = self.ssa.op(op).parent_block() else { return 0 };
        for (i, o) in self.ssa.block(b).ops().enumerate() {
            self.position.insert(o, i as u32);
        }
        self.position.get(&op).copied().unwrap_or(0)
    }

    /// region `r` 里块 `a` 支配块 `b`；`b` 不可达时算支配
    fn block_dominates(&mut self, r: RegionId, a: BlockId, b: BlockId) -> bool {
        let ssa = self.ssa;
        let (blocks, dom) = self.trees.entry(r).or_insert_with(|| {
            let blocks = ssa.region(r).blocks().to_vec();
            let idx = |x: BlockId| blocks.iter().position(|&y| y == x);
            let succs: Vec<Vec<usize>> = blocks.iter().map(|&x| ssa.block(x).last_op().map(|t| ssa.op(t).successors().iter().filter_map(|&s| idx(s)).collect()).unwrap_or_default()).collect();
            let dom = Dominators::new(&succs);
            (blocks, dom)
        });
        let (Some(ia), Some(mut ib)) = (blocks.iter().position(|&x| x == a), blocks.iter().position(|&x| x == b)) else { return false };
        if dom.idom[ib].is_none() {
            return true;
        }
        loop {
            if ia == ib {
                return true;
            }
            match dom.idom[ib] {
                Some(p) if p != ib => ib = p,
                _ => return false,
            }
        }
    }

    /// 符号引用
    fn symbol_uses(&mut self, op: OpId) -> Result<(), String> {
        let o = self.ssa.op(op);
        if let Some(call) = o.get::<func::Call>() {
            let name = Self::leaf(&call.callee);
            let f = self.lookup(op, &name).and_then(|f| self.ssa.op(f).get::<func::FuncOp>());
            let Some(f) = f else { return Err(format!("'{name}' does not reference a valid function")) };
            let Some(ft) = f.function_type.function() else { return Ok(()) };
            if ft.inputs.len() != call.operands.len() {
                return Err(String::from("incorrect number of operands for callee"));
            }
            for (i, (want, &v)) in ft.inputs.iter().zip(&call.operands).enumerate() {
                let got = self.ssa.value(v).ty();
                if want != got {
                    return Err(format!("operand type mismatch: expected operand type '{want}', but provided '{got}' for operand number {i}"));
                }
            }
            if ft.results.len() != call.results.len() {
                return Err(String::from("incorrect number of results for callee"));
            }
            if let Some(i) = ft.results.iter().zip(&call.results).position(|(a, b)| a != b) {
                return Err(format!("result type mismatch at index {i}"));
            }
        } else if let Some(g) = o.get::<memref::GetGlobalOp>() {
            let name = Self::leaf(&g.name);
            let global = self.lookup(op, &name).and_then(|x| self.ssa.op(x).get::<memref::GlobalOp>());
            let Some(global) = global else { return Err(format!("'{name}' does not reference a valid global memref")) };
            if global.type_ != g.result {
                return Err(format!("result type {} does not match type {} of the global memref @{name}", Self::quoted(&g.result), Self::quoted(&global.type_)));
            }
        } else if let Some(call) = o.get::<llvm::CallOp>()
            && let Some(callee) = &call.callee
        {
            let name = Self::leaf(callee);
            // 同 MLIR：被调的可以是函数、别名或 ifunc
            let valid = self.lookup(op, &name).is_some_and(|x| {
                let x = self.ssa.op(x);
                x.is::<llvm::LLVMFuncOp>() || x.is::<llvm::AliasOp>() || x.is::<llvm::IFuncOp>()
            });
            if !valid {
                return Err(format!("'{name}' does not reference a valid LLVM function"));
            }
        }
        Ok(())
    }

    /// 在离 `from` 最近的符号表里找；符号表 op 本身是 `from` 时从它外层找（同 MLIR：符号引用从使用者的父表起查）
    fn lookup(&mut self, from: OpId, name: &str) -> Option<OpId> {
        let start = self.ssa.op(from).parent_op()?;
        self.tables.lookup_near(self.ctx, self.symbols, self.ssa, start, name)
    }

    /// 符号引用的最后一段（`@a::@b` 的 `b`）
    fn leaf(a: &Attribute<'_>) -> String {
        match a {
            Attribute::SymbolRef(path) => path.last().map(|s| String::from(&**s)).unwrap_or_default(),
            _ => String::new(),
        }
    }

    fn quoted(t: &Type<'_>) -> String {
        format!("'{t}'")
    }
}
