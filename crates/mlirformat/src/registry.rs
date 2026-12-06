use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Context, Dialect, Op, Operation, OperationState};

use crate::{Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

/// 注册进方言的一个 op 类型，以 `Box<dyn RegisteredOp>` 存放，取出直接可用。
///
/// 解析经 op 结构体的 [`IRParse`] 完成（格式由它确认），再经 [`Op::state`] 写回成通用的 [`Operation`]；
/// 打印先 `TryFrom<&Operation>` 取得结构体，再经 [`IRPrint`]。
pub trait RegisteredOp: Send + Sync {
    /// op 名，不含方言前缀
    fn name(&self) -> &str;

    /// 所属方言命名空间
    fn dialect(&self) -> &str;

    /// region 是否与外部隔离
    fn isolated(&self) -> bool;

    /// region 内 op 的默认方言
    fn default_dialect(&self) -> &str;

    /// 原始 `op` 能否转成此 op 结构体
    fn accepts(&self, op: &Operation<'_>) -> bool;

    /// 经结构体的 [`IRParse`] 读 custom 形式，写回成建 op 所需的状态
    fn parse<'a>(&self, ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<OperationState<'a>, ParseError>;

    /// 经结构体的 [`IRPrint`] 打印 custom 形式；`op` 不是此结构体时为 `None`
    fn print(&self, op: &Operation<'_>, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> Option<String>;

    /// 结构体给出的结果名字
    fn result_names(&self, op: &Operation<'_>, ssa: &SsaCfg<'_>) -> Vec<Option<String>>;
}

/// op 类型 `T` 的 [`RegisteredOp`] 实现
struct Registered<T>(PhantomData<fn() -> T>);

impl<T> RegisteredOp for Registered<T>
where
    T: for<'a> Op<'a> + for<'a> IRParse<'a> + IRPrint,
{
    fn name(&self) -> &str {
        <T as Op<'_>>::NAME
    }

    fn dialect(&self) -> &str {
        <T as Op<'_>>::DIALECT
    }

    fn isolated(&self) -> bool {
        <T as Op<'_>>::ISOLATED_FROM_ABOVE
    }

    fn default_dialect(&self) -> &str {
        <T as Op<'_>>::DEFAULT_DIALECT
    }

    fn accepts(&self, op: &Operation<'_>) -> bool {
        T::try_from(op).is_ok()
    }

    fn parse<'a>(&self, ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<OperationState<'a>, ParseError> {
        let t = <T as IRParse<'a>>::ir_parse(ctx, ssa, p)?;
        Ok(<T as Op<'a>>::state(&t))
    }

    fn print(&self, op: &Operation<'_>, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> Option<String> {
        T::try_from(op).ok().map(|t| t.ir_print(ctx, ssa, p))
    }

    fn result_names(&self, op: &Operation<'_>, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        T::try_from(op).map(|t| t.result_names(ssa)).unwrap_or_default()
    }
}

/// 方言已注册的 op：按 op 名（不含方言前缀）索引。
#[derive(Default)]
pub struct OpTable {
    index: BTreeMap<&'static str, Box<dyn RegisteredOp>>,
}

impl OpTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// op 名（不含前缀）对应的已注册 op。
    pub fn get(&self, name: &str) -> Option<&dyn RegisteredOp> {
        self.index.get(name).map(|b| &**b)
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }
}

impl core::fmt::Debug for OpTable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_set().entries(self.index.keys()).finish()
    }
}

/// 方言的 op 注册与查找：`dialect.register_op::<AddOp>()`；
/// 注册后按完整 op 名（`dialect.op`）匹配前缀、快速查找。
///
/// 注册的 op 结构体不带生命周期参数（数据为 `'static`），以便同一张表用于任意来源的文本。
pub trait DialectRegistry: Dialect {
    fn ops(&self) -> &OpTable;

    fn ops_mut(&mut self) -> &mut OpTable;

    /// 注册 op 类型 `T`（重复注册覆盖原项）。
    ///
    /// # Panics
    ///
    /// `T::DIALECT` 不是本方言时。
    fn register_op<T>(&mut self)
    where
        T: for<'a> Op<'a> + for<'a> IRParse<'a> + IRPrint + 'static,
    {
        let (name, dialect) = (<T as Op<'_>>::NAME, <T as Op<'_>>::DIALECT);
        assert_eq!(dialect, Self::NAMESPACE, "op {dialect}.{name} 不属于方言 {}", Self::NAMESPACE);
        self.ops_mut().index.insert(name, Box::new(Registered::<T>(PhantomData)));
    }

    /// 完整 op 名是否带本方言前缀；带则返回去掉前缀后的 op 名。
    fn strip_prefix(name: &str) -> Option<&str> {
        name.strip_prefix(Self::NAMESPACE)?.strip_prefix('.')
    }

    /// 按完整 op 名查找已注册的 op。
    fn lookup(&self, name: &str) -> Option<&dyn RegisteredOp> {
        self.ops().get(Self::strip_prefix(name)?)
    }
}

/// 解析与打印时可用的全部方言：按命名空间索引各方言的 op 表。
#[derive(Debug, Default)]
pub struct Dialects {
    tables: BTreeMap<&'static str, OpTable>,
}

impl Dialects {
    pub fn new() -> Self {
        Self::default()
    }

    /// 加入方言 `d`（取走它已注册的 op）。
    pub fn add<D: DialectRegistry>(&mut self, mut d: D) {
        let ops = core::mem::take(d.ops_mut());
        self.tables.insert(D::NAMESPACE, ops);
    }

    /// 按完整 op 名（`dialect.op`）查找：先按第一个 `.` 前的命名空间定位方言，再在其表中查 op 名。
    pub fn lookup(&self, name: &str) -> Option<&dyn RegisteredOp> {
        let (ns, op) = name.split_once('.')?;
        self.tables.get(ns)?.get(op)
    }
}
