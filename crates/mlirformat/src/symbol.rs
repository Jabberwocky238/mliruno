//! 符号：带符号的 op（`func.func`、`llvm.func`、`memref.global` 等）各自实现 [`Symbol`]，从自己的字段给出符号名、可见性与
//! 链接属性；[`SymbolOp`] 是 [`Table`] 的表项，经它读任意 op 的这些信息。
//!
//! [`SymbolTable`] 是一个符号表 op（一个 region、一个块，如 `builtin.module`）里"符号名 → op"的缓存，[`SymbolTables`] 是一次运行里
//! 按符号表 op 缓存的多张（同 MLIR 的 `SymbolTable`、`SymbolTableCollection`）：建表时扫一遍块，之后是哈希查找；增删符号经它的
//! 方法，缓存跟着改。缓存由用它的 pass 持有，不放进 [`StaticSingleAssignment`]。没有"谁引用了这个符号"的 use 列表，要时自己扫。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;

use mlircontext::{Context, IdMap, Interners, Op, OpId, StaticSingleAssignment, Traits};

use crate::dialects::{builtin, func, gpu, llvm, memref, ml_program, tosa, transform};
use crate::{Entry, Table, Typed, mlir};

/// 符号 op：符号名、符号表里的可见性、链接属性。由 op 结构体从自己的字段返回，不按属性名在 `Operation` 上查
pub trait Symbol {
    /// 符号名（`sym_name`）；匿名的（如不带名字的 `builtin.module`）为空串
    fn name<'s>(&'s self, itn: &'s Interners) -> &'s str;

    /// 符号表里的可见性（`sym_visibility`）
    fn visibility(&self, itn: &Interners) -> SymbolVisibility;

    /// 链接属性：llvm 方言取自己的 `linkage`，其余按各自语义给缺省值
    fn linkage(&self, itn: &Interners) -> Linkage;

    /// 直接从 `op` 读符号名；不是这种 op 时为 `None`。属性多的 op 改写它，不必转出整个结构体
    fn name_at(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<String>
    where
        Self: Sized + Op,
    {
        ssa.op(op).get::<Self>().map(|t| String::from(t.name(ssa.cfg().interners())))
    }

    /// 直接从 `op` 读链接属性，同 [`Self::name_at`]
    fn linkage_at(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Linkage>
    where
        Self: Sized + Op,
    {
        ssa.op(op).get::<Self>().map(|t| t.linkage(ssa.cfg().interners()))
    }
}

/// 符号可见性：`public`（缺省）、`private`（只在所在符号表里）、`nested`（外层符号表也能看见，但不出模块）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SymbolVisibility {
    #[default]
    Public,
    Private,
    Nested,
}

impl SymbolVisibility {
    /// `sym_visibility` 的取值；没有该属性或不认识时为 `Public`
    #[inline]
    pub fn from_word(w: Option<&str>) -> Self {
        match w {
            Some("private") => SymbolVisibility::Private,
            Some("nested") => SymbolVisibility::Nested,
            _ => SymbolVisibility::Public,
        }
    }
}

/// 链接属性：决定目标文件里符号的绑定（局部 / 全局 / 弱）与是否进 COMDAT
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64", dialect = "llvm.linkage")]
pub enum Linkage {
    /// 只在本模块可见，连符号表都不进
    #[case = "private"]
    Private,
    /// 只在本模块可见（局部符号）
    #[case = "internal"]
    Internal,
    /// 定义只供优化参考，实际由别的模块给出
    #[case = "available_externally"]
    AvailableExternally,
    /// 同名定义可合并，没人用可以丢
    #[case = "linkonce"]
    Linkonce,
    /// 同名定义可合并（弱符号）
    #[case = "weak"]
    Weak,
    /// 未初始化的公共块
    #[case = "common"]
    Common,
    /// 同名数组首尾相接
    #[case = "appending"]
    Appending,
    /// 外部弱引用：找不到时为空
    #[case = "extern_weak"]
    ExternWeak,
    /// 同 `linkonce`，且各定义保证等价
    #[case = "linkonce_odr"]
    LinkonceOdr,
    /// 同 `weak`，且各定义保证等价
    #[case = "weak_odr"]
    WeakOdr,
    /// 全局可见
    #[case = "external"]
    External,
}

impl Linkage {
    /// 目标文件里是局部符号
    #[inline]
    pub fn is_local(self) -> bool {
        matches!(self, Linkage::Private | Linkage::Internal)
    }

    /// 目标文件里是弱符号
    #[inline]
    pub fn is_weak(self) -> bool {
        matches!(self, Linkage::Linkonce | Linkage::LinkonceOdr | Linkage::Weak | Linkage::WeakOdr | Linkage::ExternWeak | Linkage::Common)
    }

    /// 同名定义要合并（放进 COMDAT）
    #[inline]
    pub fn is_mergeable(self) -> bool {
        matches!(self, Linkage::Linkonce | Linkage::LinkonceOdr | Linkage::Weak | Linkage::WeakOdr)
    }
}

/// [`Table`] 的表项：从 op 取出具体结构体，经 [`Symbol`] 给出符号信息；不是登记的那种 op 时为 `None`
pub trait SymbolOp {
    fn name(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<String>;
    fn visibility(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<SymbolVisibility>;
    fn linkage(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Linkage>;
}

impl<T: Symbol + Op> SymbolOp for Typed<T> {
    #[inline]
    fn name(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<String> {
        T::name_at(ssa, op)
    }

    #[inline]
    fn visibility(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<SymbolVisibility> {
        ssa.op(op).get::<T>().map(|t| t.visibility(ssa.cfg().interners()))
    }

    #[inline]
    fn linkage(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Linkage> {
        T::linkage_at(ssa, op)
    }
}

impl<T: Symbol + Op + 'static> Entry<T> for dyn SymbolOp {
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
    pub fn symbol_name(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<String> {
        self.handler(ssa, op)?.name(ssa, op).filter(|n| !n.is_empty())
    }

    #[inline]
    pub fn symbol_visibility(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<SymbolVisibility> {
        self.handler(ssa, op)?.visibility(ssa, op)
    }

    #[inline]
    pub fn symbol_linkage(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Linkage> {
        self.handler(ssa, op)?.linkage(ssa, op)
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
    pub fn new(symbols: &Table<dyn SymbolOp>, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Self> {
        let &[r] = ssa.op(op).regions() else { return None };
        let &[b] = ssa.region(r).blocks() else { return None };
        let mut names = IdMap::default();
        for o in ssa.block(b).ops() {
            if let Some(n) = symbols.symbol_name(ssa, o) {
                names.entry(n).or_insert(o);
            }
        }
        Some(Self { op, names })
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
    pub fn insert(&mut self, symbols: &Table<dyn SymbolOp>, ssa: &StaticSingleAssignment<'_>, sym: OpId) -> bool {
        let Some(n) = symbols.symbol_name(ssa, sym) else { return false };
        if self.names.contains_key(&n) {
            return false;
        }
        self.names.insert(n, sym);
        true
    }

    /// 删掉符号 `name`：从块里删去它的 op，缓存里也去掉；没有时返回 `None`
    pub fn erase(&mut self, ssa: &mut StaticSingleAssignment<'_>, name: &str) -> Option<OpId> {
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

/// 按符号表 op 缓存的符号表：每张第一次用到时建，之后复用
#[derive(Debug, Clone, Default)]
pub struct SymbolTables {
    tables: BTreeMap<OpId, SymbolTable>,
}

impl SymbolTables {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// 符号表 op `op` 的表（没有就建）；`op` 不是"一个 region、一个块"时为 `None`
    pub fn get(&mut self, symbols: &Table<dyn SymbolOp>, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&mut SymbolTable> {
        if !self.tables.contains_key(&op) {
            let t = SymbolTable::new(symbols, ssa, op)?;
            self.tables.insert(op, t);
        }
        self.tables.get_mut(&op)
    }

    /// 离 `op` 最近的符号表 op：`op` 自己或往外第一个带 `SymbolTable` trait 的 op
    pub fn nearest(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<OpId> {
        let o = ssa.op(op);
        core::iter::once(op).chain(o.ancestors()).find(|&a| ctx.has_trait(ssa.op(a).data(), Traits::SYMBOL_TABLE))
    }

    /// 在离 `from` 最近的符号表里找 `name`
    pub fn lookup_near(&mut self, ctx: &Context, symbols: &Table<dyn SymbolOp>, ssa: &StaticSingleAssignment<'_>, from: OpId, name: &str) -> Option<OpId> {
        let t = Self::nearest(ctx, ssa, from)?;
        self.get(symbols, ssa, t)?.lookup(name)
    }

    /// 符号表 op 被删或整体改了：丢掉它的缓存
    #[inline]
    pub fn invalidate(&mut self, op: OpId) {
        self.tables.remove(&op);
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::{Context, StaticSingleAssignment};

    use super::*;
    use crate::dialects::arith;
    use crate::{Cases, Dialect, Dialects};

    #[test]
    fn words_and_numbers_follow_llvm() {
        assert_eq!(Linkage::from_word("linkonce_odr"), Some(Linkage::LinkonceOdr));
        assert_eq!(Linkage::External.word(), "external");
        // 整数同 LLVMEnums.td：private 0 … external 10
        assert_eq!((Linkage::Private.index(), Linkage::External.index()), (0, 10));
        assert!(Linkage::Internal.is_local() && Linkage::WeakOdr.is_weak() && Linkage::WeakOdr.is_mergeable());
        assert!(!Linkage::External.is_local() && !Linkage::ExternWeak.is_mergeable());
    }

    fn dialects() -> Dialects {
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
        let mut cfg = ds.parse(&ctx, SRC, &crate::test_exec()).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let symbols: Table<dyn SymbolOp> = Table::symbols();
        let m = ssa.block(ssa.cfg().top()).first_op().unwrap();
        let mut t = SymbolTable::new(&symbols, &ssa, m).unwrap();
        assert_eq!(t.len(), 2);
        let f = t.lookup("f").unwrap();
        assert_eq!(symbols.symbol_visibility(&ssa, f), Some(SymbolVisibility::Private));
        assert_eq!(symbols.symbol_linkage(&ssa, f), Some(Linkage::Internal));
        assert_eq!(symbols.symbol_linkage(&ssa, t.lookup("g").unwrap()), Some(Linkage::External));
        // 同名不能再记；删掉之后查不到
        assert!(!t.insert(&symbols, &ssa, f));
        assert_eq!(t.erase(&mut ssa, "f"), Some(f));
        assert!(t.lookup("f").is_none() && !ssa.op(f).exists());
        // 不是一个 region、一个块的 op 建不成表
        let add = ssa.cfg().all_ops().find(|&o| ssa.op(o).is::<arith::AddI>());
        assert!(add.is_none() || SymbolTable::new(&symbols, &ssa, add.unwrap()).is_none());
    }

    #[test]
    fn nearest_table_from_inside() {
        let mut b = builtin::BuiltinDialect::default();
        b.register_op::<builtin::ModuleOp>();
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::AddI>();
        let mut ds = Dialects::new();
        ds.add(b);
        ds.add(f);
        ds.add(a);
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let src = "module {\n  module @inner {\n    func.func @h(%arg0: i32) -> i32 {\n      %0 = arith.addi %arg0, %arg0 : i32\n      return %0 : i32\n    }\n  }\n  func.func @g() {\n    return\n  }\n}\n";
        let mut cfg = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let symbols: Table<dyn SymbolOp> = Table::symbols();
        let add = ssa.cfg().all_ops().find(|&o| ssa.op(o).is::<arith::AddI>()).unwrap();
        let inner = SymbolTables::nearest(&ctx, &ssa, add).unwrap();
        assert_eq!(symbols.symbol_name(&ssa, inner).as_deref(), Some("inner"));
        let mut ts = SymbolTables::new();
        // 内层表里有 @h 没有 @g；外层反之
        assert!(ts.lookup_near(&ctx, &symbols, &ssa, add, "h").is_some());
        assert!(ts.lookup_near(&ctx, &symbols, &ssa, add, "g").is_none());
        let outer = SymbolTables::nearest(&ctx, &ssa, ssa.op(inner).parent_op().unwrap()).unwrap();
        assert!(ts.get(&symbols, &ssa, outer).unwrap().lookup("g").is_some());
    }
}
