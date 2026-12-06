use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use core::marker::PhantomData;

use mlircontext::{Context, Dialect, Op, Operation};

use crate::IRPrint;

/// 注册进方言的一个 op 类型，以 `Box<dyn RegisteredOp>` 存放，取出直接可用。
pub trait RegisteredOp: Send + Sync {
    /// op 名，不含方言前缀
    fn name(&self) -> &str;

    /// 所属方言命名空间
    fn dialect(&self) -> &str;

    /// 把原始 `op` 按此 op 类型打印成 IR 文字；`op` 不是此类型时为 `None`。
    fn ir_print(&self, op: &Operation<'_>, ctx: &Context) -> Option<String>;
}

/// op 类型 `T` 的 [`RegisteredOp`] 实现
struct Registered<T>(PhantomData<fn() -> T>);

impl<T> RegisteredOp for Registered<T>
where
    T: for<'a> Op<'a> + IRPrint,
{
    fn name(&self) -> &str {
        <T as Op<'_>>::NAME
    }

    fn dialect(&self) -> &str {
        <T as Op<'_>>::DIALECT
    }

    fn ir_print(&self, op: &Operation<'_>, ctx: &Context) -> Option<String> {
        T::try_from(op).ok().map(|t| t.ir_print(ctx))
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
        T: for<'a> Op<'a> + IRPrint + 'static,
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
