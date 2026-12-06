use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use core::marker::PhantomData;

use mlircontext::{Dialect, Op, Operation};

/// 注册进方言的一个 op 类型，以 `Box<dyn RegisteredOp>` 存放，取出直接可用。
///
/// SSACFG 的读入 / 写出只操作通用的 [`Operation`]；结构化 op 结构体服务于 mlirpass，
/// 这里只记录它的名字，并能判断某个 `Operation` 是否可转成它。
pub trait RegisteredOp: Send + Sync {
    /// op 名，不含方言前缀
    fn name(&self) -> &str;

    /// 所属方言命名空间
    fn dialect(&self) -> &str;

    /// 原始 `op` 能否转成此 op 结构体（`TryFrom<&Operation>` 成功）。
    fn accepts(&self, op: &Operation<'_>) -> bool;
}

/// op 类型 `T` 的 [`RegisteredOp`] 实现
struct Registered<T>(PhantomData<fn() -> T>);

impl<T> RegisteredOp for Registered<T>
where
    T: for<'a> Op<'a>,
{
    fn name(&self) -> &str {
        <T as Op<'_>>::NAME
    }

    fn dialect(&self) -> &str {
        <T as Op<'_>>::DIALECT
    }

    fn accepts(&self, op: &Operation<'_>) -> bool {
        T::try_from(op).is_ok()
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
        T: for<'a> Op<'a> + 'static,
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
