//! 全局校验（SPEC 12.13）：跨 op、跨 region 的约束，op 自己的约束不在这里（写在 op 定义的 traits 里）。
//!
//! - 支配：值先定义后使用（MLIR `verifyDominance`）。同一块里定义在前；不同块时定义所在的块支配使用处（使用处先提到
//!   定义所在的 region 里）；用在定义它的 op 自己的 region 里不行；图 region（`HasOnlyGraphRegion`）里同一块不论先后；
//!   不可达的块里的使用不查（同 MLIR）。
//! - 符号引用（MLIR `SymbolUserOpInterface::verifySymbolUses`）：`func.call` 的被调函数存在、实参 / 结果的个数与类型
//!   与签名一致；`func.constant` 引用的函数存在、类型一致；`memref.get_global` 的全局存在、类型一致；`llvm.call` 的被调函数（函数、别名或 ifunc）存在。
//!
//! 不自动跑：需要时调 [`Verifier::verify`]（uno-opt 的选项、测试、调试某个 pass）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, Context, IdMap, OpId, RegionId, Traits, Type};
use mlirformat::dialects::{func, llvm, memref};
use mlirformat::{Def, SsaCfg, SymbolOp, SymbolTables, Table, VerifyMsg};

use moremath::DomTree;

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
            run.op(op).map_err(|m| VerifyError { op, message: VerifyMsg::from(m).line(ssa.op(op).name()) })?;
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
    /// region 的块序号与支配树
    trees: IdMap<RegionId, (IdMap<BlockId, usize>, DomTree)>,
}

impl Run<'_, '_, '_> {
    fn op(&mut self, op: OpId) -> Result<(), String> {
        // 同 MLIR：不可达的块里的 op 不查操作数的支配（可以引用自己，如 `%a = arith.addi %a, %c`）
        let ssa = self.ssa;
        let unreachable = ssa.op(op).parent_block().and_then(|b| Some((ssa.block(b).parent()?, b))).is_some_and(|(r, b)| !self.reachable(r, b));
        let operands = if unreachable { &[][..] } else { ssa.op(op).operands() };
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

    /// region `r` 里块 `b` 从入口可达
    fn reachable(&mut self, r: RegionId, b: BlockId) -> bool {
        let (index, dom) = self.tree(r);
        index.get(&b).is_none_or(|&i| dom.reachable(i))
    }

    /// region `r` 的块与支配树（第一次用到时建）
    fn tree(&mut self, r: RegionId) -> &(IdMap<BlockId, usize>, DomTree) {
        let ssa = self.ssa;
        self.trees.entry(r).or_insert_with(|| {
            let blocks = ssa.region(r).blocks();
            // 块 → 序号（同一块出现多次时取第一次，同原来的线性 position）
            let mut index: IdMap<BlockId, usize> = IdMap::default();
            for (i, &b) in blocks.iter().enumerate() {
                index.entry(b).or_insert(i);
            }
            let succs: Vec<Vec<usize>> = blocks.iter().map(|&x| ssa.block(x).last_op().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default()).collect();
            let dom = DomTree::new(&succs[..], 0);
            (index, dom)
        })
    }

    /// region `r` 里块 `a` 支配块 `b`；`b` 不可达时算支配
    fn block_dominates(&mut self, r: RegionId, a: BlockId, b: BlockId) -> bool {
        let (index, dom) = self.tree(r);
        let (Some(&ia), Some(&ib)) = (index.get(&a), index.get(&b)) else { return false };
        !dom.reachable(ib) || dom.dominates(ia, ib)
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
            if let Some(i) = ft.results.iter().zip(&call.results).position(|(a, &b)| a != self.ssa.interners().legacy_type(b)) {
                return Err(format!("result type mismatch at index {i}"));
            }
        } else if let Some(c) = o.get::<func::Constant>() {
            let name = Self::leaf(&c.value);
            let f = self.lookup(op, &name).and_then(|f| self.ssa.op(f).get::<func::FuncOp>());
            let Some(f) = f else { return Err(format!("reference to undefined function '{name}'")) };
            if &f.function_type != self.ssa.interners().legacy_type(c.result) {
                return Err(String::from("reference to function with mismatched type"));
            }
        } else if let Some(g) = o.get::<memref::GetGlobalOp>() {
            let name = Self::leaf(&g.name);
            let global = self.lookup(op, &name).and_then(|x| self.ssa.op(x).get::<memref::GlobalOp>());
            let Some(global) = global else { return Err(format!("'{name}' does not reference a valid global memref")) };
            if global.type_ != self.ssa.interners().legacy_type(g.result).clone() {
                return Err(format!("result type {} does not match type {} of the global memref @{name}", Self::quoted(self.ssa.interners().legacy_type(g.result)), Self::quoted(&global.type_)));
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

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, builtin, cf, func};
    use mlirformat::Dialects;

    use super::*;

    fn verify(src: &str) -> Result<(), String> {
        let mut ds = Dialects::new();
        ds.add(builtin::BuiltinDialect::all());
        ds.add(func::FuncDialect::all());
        ds.add(arith::ArithDialect::all());
        ds.add(cf::CfDialect::all());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        let top = ssa.block(ssa.top()).ops().next().expect("有顶层 op");
        Verifier::new().verify(&ctx, &ssa, top).map_err(|e| String::from(e.message()))
    }

    /// 同 MLIR：不可达的块里可以引用自己（上游 Dialect/Arith/canonicalize.mlir @unreachable）
    #[test]
    fn unreachable_block_not_checked() {
        let src = "func.func @unreachable() {
  return
^bb1:
  %c1_i64 = arith.constant 1 : i64
  %0 = arith.addi %0, %c1_i64 : i64
  cf.br ^bb1
}
";
        assert_eq!(verify(src), Ok(()));
    }

    /// 可达的块里仍报
    #[test]
    fn reachable_self_use() {
        let src = "func.func @f() {
  cf.br ^bb1
^bb1:
  %c1_i64 = arith.constant 1 : i64
  %0 = arith.addi %0, %c1_i64 : i64
  cf.br ^bb1
}
";
        assert_eq!(verify(src), Err(String::from("'arith.addi' op operand #0 does not dominate this use")));
    }

    /// `func.constant` 引用的函数（上游 Dialect/Func/invalid.mlir）
    #[test]
    fn func_constant_symbol() {
        let undefined = "module {\n  func.func @f() {\n    %x = constant @qux : (i32) -> ()\n    return\n  }\n}\n";
        assert_eq!(verify(undefined), Err(String::from("'func.constant' op reference to undefined function 'qux'")));
        let mismatch = "module {\n  func.func @foo() {\n    %x = constant @foo : (i32) -> ()\n    return\n  }\n}\n";
        assert_eq!(verify(mismatch), Err(String::from("'func.constant' op reference to function with mismatched type")));
    }
}
