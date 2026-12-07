//! 给 mlircontext / mlirformat 的类型补的方法（扩展 trait）：多个行为、pass 共用的查询放这里，不写成自由函数。

use mlircontext::{Dim, Op, ShapedKind, Type, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::arith;

/// [`Type`] 上的查询
pub(crate) trait TypeExt {
    /// memref 类型
    fn is_memref(&self) -> bool;

    /// 有可伸缩维（`vector<[4]xf32>`）
    fn is_scalable(&self) -> bool;
}

impl TypeExt for Type<'_> {
    fn is_memref(&self) -> bool {
        self.shaped().is_some_and(|s| s.kind == ShapedKind::MemRef)
    }

    fn is_scalable(&self) -> bool {
        self.shape().is_some_and(|s| s.iter().any(|d| matches!(d, Dim::Scalable(_))))
    }
}

/// [`SsaCfg`] 上的查询（不需要行为表的；要按折叠表认常量的用 `Rewriter` 的 `const_*`）
pub(crate) trait SsaExt<'a> {
    /// `v` 由 op `T` 定义时取出它
    fn def_of<T: Op<'a>>(&self, v: ValueId) -> Option<T>;

    /// `v` 由 `arith.constant` 定义的整数值（标量，按有符号截成 i64）
    fn arith_i64(&self, v: ValueId) -> Option<i64>;
}

impl<'a> SsaExt<'a> for SsaCfg<'a> {
    fn def_of<T: Op<'a>>(&self, v: ValueId) -> Option<T> {
        self.get::<T>(self.defining_op(v)?)
    }

    fn arith_i64(&self, v: ValueId) -> Option<i64> {
        let c = self.def_of::<arith::Constant>(v)?;
        i64::try_from(c.value.int().ok()?).ok()
    }
}
