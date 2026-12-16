//! `#arith.fastmath<..>` / `#llvm.fastmath<..>` 的标志查询：读入时已按 MLIR 位枚举规范化（标志按声明顺序，全有写 `fast`）

use mlircontext::Attribute;

/// fastmath 属性的查询，实现在 [`Attribute`] 上
pub trait FastMathFlags {
    /// 含标志 `flag`（`nnan`、`contract` 等；写成 `fast` 时都含）；不是 fastmath 属性为假
    fn fastmath_flag(&self, flag: &str) -> bool;
}

impl FastMathFlags for Attribute<'_> {
    fn fastmath_flag(&self, flag: &str) -> bool {
        let Attribute::Extended { ext, .. } = self else { return false };
        if !matches!(&*ext.name, "arith.fastmath" | "llvm.fastmath") {
            return false;
        }
        ext.inner().is_some_and(|b| b.split(',').map(str::trim).any(|f| f == flag || f == "fast"))
    }
}
