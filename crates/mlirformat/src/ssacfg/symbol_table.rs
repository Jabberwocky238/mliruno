//! [`SymbolTable`]：符号表 op（一个 region、一个块，如 `builtin.module`）里"符号名 → op"的缓存；
//! [`SymbolOp`]：[`Table`] 的表项，经 [`Symbol`] 读出带符号的 op 的名字、可见性与链接属性。
//!
//! 同 MLIR 的 `SymbolTable`：建表时扫一遍块，之后 [`lookup`](SymbolTable::lookup) 是哈希查找；增删符号经它的方法，
//! 缓存跟着改。缓存不放进 [`SsaCfg`]，由用它的 pass 在一次运行里持有（多张表见 [`SymbolTables`](super::SymbolTables)）。
//! 没有"谁引用了这个符号"的 use 列表，要时自己扫（同 MLIR `getSymbolUses`）。

use alloc::boxed::Box;
use alloc::string::String;

use mlircontext::{IdMap, Op, OpId};

use super::SsaCfg;
use super::op_ref::OpRef;
use crate::dialects::{builtin, func, gpu, llvm, memref, ml_program, tosa, transform};
use crate::{Entry, Linkage, Symbol, SymbolVisibility, Table, Typed};

/// [`Table`] 的表项：从 op 取出具体结构体，经 [`Symbol`] 给出符号信息；不是登记的那种 op 时为 `None`
pub trait SymbolOp {
    fn name(&self, op: OpRef<&SsaCfg<'_>>) -> Option<String>;
    fn visibility(&self, op: OpRef<&SsaCfg<'_>>) -> Option<SymbolVisibility>;
    fn linkage(&self, op: OpRef<&SsaCfg<'_>>) -> Option<Linkage>;
}

impl<T: Symbol + for<'a> Op<'a>> SymbolOp for Typed<T> {
    #[inline]
    fn name(&self, op: OpRef<&SsaCfg<'_>>) -> Option<String> {
        op.get::<T>().map(|t| String::from(t.name()))
    }

    #[inline]
    fn visibility(&self, op: OpRef<&SsaCfg<'_>>) -> Option<SymbolVisibility> {
        op.get::<T>().map(|t| t.visibility())
    }

    #[inline]
    fn linkage(&self, op: OpRef<&SsaCfg<'_>>) -> Option<Linkage> {
        op.get::<T>().map(|t| t.linkage())
    }
}

impl<T: Symbol + for<'a> Op<'a> + 'static> Entry<T> for dyn SymbolOp {
    #[inline]
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

impl Table<dyn SymbolOp> {
    /// 登记了上游方言全部带符号的 op 的表
    pub fn symbols() -> Self {
        let mut t = Self::new();
        t.add::<builtin::ModuleOp>()
            .add::<func::FuncOp>()
            .add::<memref::GlobalOp>()
            .add::<ml_program::GlobalOp>()
            .add::<ml_program::FuncOp>()
            .add::<ml_program::SubgraphOp>()
            .add::<llvm::LLVMFuncOp>()
            .add::<llvm::GlobalOp>()
            .add::<llvm::AliasOp>()
            .add::<llvm::IFuncOp>()
            .add::<llvm::ComdatOp>()
            .add::<llvm::ComdatSelectorOp>()
            .add::<gpu::GPUModuleOp>()
            .add::<gpu::BinaryOp>()
            .add::<tosa::VariableOp>()
            .add::<transform::NamedSequenceOp>();
        t
    }

    /// `op` 的符号名；不是登记过的符号 op、或没有名字（匿名 `builtin.module`）为 `None`
    #[inline]
    pub fn symbol_name(&self, op: OpRef<&SsaCfg<'_>>) -> Option<String> {
        self.get(op.name())?.name(op).filter(|n| !n.is_empty())
    }

    #[inline]
    pub fn symbol_visibility(&self, op: OpRef<&SsaCfg<'_>>) -> Option<SymbolVisibility> {
        self.get(op.name())?.visibility(op)
    }

    #[inline]
    pub fn symbol_linkage(&self, op: OpRef<&SsaCfg<'_>>) -> Option<Linkage> {
        self.get(op.name())?.linkage(op)
    }
}

/// 一个符号表 op 里"符号名 → op"的缓存
#[derive(Debug, Clone)]
pub struct SymbolTable {
    op: OpId,
    names: IdMap<String, OpId>,
}

impl SymbolTable {
    /// 扫 `op` 的块建表；`op` 不是"一个 region、一个块"时为 `None`。同名的取第一个
    pub fn new(symbols: &Table<dyn SymbolOp>, op: OpRef<&SsaCfg<'_>>) -> Option<Self> {
        let ssa = op.read_ssa();
        let &[r] = op.regions() else { return None };
        let &[b] = ssa.region(r).blocks() else { return None };
        let mut names = IdMap::default();
        for o in ssa.block(b).ops() {
            if let Some(n) = symbols.symbol_name(ssa.op(o)) {
                names.entry(n).or_insert(o);
            }
        }
        Some(Self { op: op.id(), names })
    }

    /// 符号表 op
    #[inline]
    pub fn op(&self) -> OpId {
        self.op
    }

    /// 名为 `name` 的符号
    #[inline]
    pub fn lookup(&self, name: &str) -> Option<OpId> {
        self.names.get(name).copied()
    }

    /// 记下新放进块里的符号 op `sym`；名字已被占用时不改、返回 `false`
    pub fn insert(&mut self, symbols: &Table<dyn SymbolOp>, sym: OpRef<&SsaCfg<'_>>) -> bool {
        let Some(n) = symbols.symbol_name(sym) else { return false };
        if self.names.contains_key(&n) {
            return false;
        }
        self.names.insert(n, sym.id());
        true
    }

    /// 删掉符号 `name`：从块里删去它的 op，缓存里也去掉；没有时返回 `None`
    pub fn erase(&mut self, ssa: &mut SsaCfg<'_>, name: &str) -> Option<OpId> {
        let o = self.names.remove(name)?;
        ssa.op_mut(o).erase();
        Some(o)
    }

    /// 只从缓存里去掉 `name`（op 已由别处删掉或挪走时）
    #[inline]
    pub fn forget(&mut self, name: &str) -> Option<OpId> {
        self.names.remove(name)
    }

    /// 符号个数
    #[inline]
    pub fn len(&self) -> usize {
        self.names.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;

    use super::{SymbolOp, SymbolTable};
    use crate::dialects::{arith, builtin, func};
    use crate::{Dialect, Dialects, Linkage, SymbolVisibility, Table};

    pub(super) fn dialects() -> Dialects {
        let mut b = builtin::BuiltinDialect::default();
        b.register_op::<builtin::ModuleOp>();
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        f.register_op::<func::Call>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::AddI>();
        let mut d = Dialects::new();
        d.add(b);
        d.add(f);
        d.add(a);
        d
    }

    const SRC: &str = "module {
  func.func private @f(%arg0: i32) -> i32 {
    %0 = arith.addi %arg0, %arg0 : i32
    return %0 : i32
  }
  func.func @g() {
    return
  }
}
";

    #[test]
    fn lookup_insert_erase() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
        let symbols: Table<dyn SymbolOp> = Table::symbols();
        let m = ssa.block(ssa.top()).first_op().unwrap();
        let mut t = SymbolTable::new(&symbols, ssa.op(m)).unwrap();
        assert_eq!(t.len(), 2);
        let f = t.lookup("f").unwrap();
        assert_eq!(symbols.symbol_visibility(ssa.op(f)), Some(SymbolVisibility::Private));
        assert_eq!(symbols.symbol_linkage(ssa.op(f)), Some(Linkage::Internal));
        assert_eq!(symbols.symbol_linkage(ssa.op(t.lookup("g").unwrap())), Some(Linkage::External));
        // 同名不能再记；删掉之后查不到
        assert!(!t.insert(&symbols, ssa.op(f)));
        assert_eq!(t.erase(&mut ssa, "f"), Some(f));
        assert!(t.lookup("f").is_none() && !ssa.op(f).exists());
        // 不是一个 region、一个块的 op 建不成表
        let add = ssa.all_ops().find(|&o| ssa.op(o).is::<arith::AddI>());
        assert!(add.is_none() || SymbolTable::new(&symbols, ssa.op(add.unwrap())).is_none());
    }
}
