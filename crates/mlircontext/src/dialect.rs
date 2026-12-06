use alloc::collections::BTreeMap;

use crate::Op;

/// 方言已注册的 op：按 op 名（不含方言前缀）索引。
#[derive(Debug, Clone, Default)]
pub struct OpTable {
    /// op 名 -> 注册序号
    index: BTreeMap<&'static str, usize>,
}

impl OpTable {
    pub fn new() -> Self {
        Self::default()
    }

    fn insert(&mut self, name: &'static str) -> usize {
        let next = self.index.len();
        *self.index.entry(name).or_insert(next)
    }

    /// op 名（不含前缀）对应的注册序号。
    pub fn get(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }
}

/// 方言。op 只能注册到方言里：`dialect.register_op::<AddOp>()`；
/// 注册后由方言负责按完整 op 名（`dialect.op`）匹配前缀、快速查找。
pub trait Dialect {
    /// 方言命名空间，即 op 名中 `.` 之前的部分。
    const NAMESPACE: &str;

    fn ops(&self) -> &OpTable;

    fn ops_mut(&mut self) -> &mut OpTable;

    /// 注册 op 类型 `T`；返回它的注册序号（重复注册返回原序号）。
    ///
    /// # Panics
    ///
    /// `T::DIALECT` 不是本方言时。
    fn register_op<'a, T: Op<'a>>(&mut self) -> usize {
        assert_eq!(T::DIALECT, Self::NAMESPACE, "op {}.{} 不属于方言 {}", T::DIALECT, T::NAME, Self::NAMESPACE);
        self.ops_mut().insert(T::NAME)
    }

    /// 完整 op 名是否带本方言前缀；带则返回去掉前缀后的 op 名。
    fn strip_prefix<'n>(name: &'n str) -> Option<&'n str> {
        name.strip_prefix(Self::NAMESPACE)?.strip_prefix('.')
    }

    /// 按完整 op 名查找已注册的 op，返回注册序号。
    fn lookup(&self, name: &str) -> Option<usize> {
        self.ops().get(Self::strip_prefix(name)?)
    }
}
