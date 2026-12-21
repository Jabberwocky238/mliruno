//! op 的 trait 位集（`Context::declare_op` / `kind_has_trait`）：精确的存在性查询，不能有假阳性也不能有假阴性。

use mlircontext::{Context, Traits};

/// 正例：登记过的已知 trait（固定位号）与外部方言的 trait 名（动态位号，排在已知位之后）都查得到
#[test]
fn declared_traits_found() {
    let mut ctx = Context::new();
    ctx.declare_op(3, &[Traits::IS_TERMINATOR, "VendorFoo", Traits::VECTORIZABLE]);
    assert!(ctx.kind_has_trait(3, Traits::IS_TERMINATOR));
    assert!(ctx.kind_has_trait(3, Traits::VECTORIZABLE));
    assert!(ctx.kind_has_trait(3, "VendorFoo"));
}

/// 反例：同一个 op 没登记的 trait（已知的、外部的、从没见过的名字）都没有；别的 op 编号、没登记的编号都没有
#[test]
fn undeclared_traits_absent() {
    let mut ctx = Context::new();
    ctx.declare_op(3, &[Traits::IS_TERMINATOR, "VendorFoo"]);
    ctx.declare_op(5, &["VendorBar"]);
    assert!(!ctx.kind_has_trait(3, Traits::NO_MEMORY_EFFECT));
    assert!(!ctx.kind_has_trait(3, "VendorBar"));
    assert!(!ctx.kind_has_trait(3, "NeverSeen"));
    assert!(!ctx.kind_has_trait(5, Traits::IS_TERMINATOR));
    assert!(!ctx.kind_has_trait(4, Traits::IS_TERMINATOR));
    assert!(!ctx.kind_has_trait(99, "VendorFoo"));
}

/// 重新登记覆盖原来的位集（不是并上去）
#[test]
fn redeclare_replaces() {
    let mut ctx = Context::new();
    ctx.declare_op(1, &[Traits::IS_TERMINATOR]);
    ctx.declare_op(1, &[Traits::IS_COMMUTATIVE]);
    assert!(ctx.kind_has_trait(1, Traits::IS_COMMUTATIVE));
    assert!(!ctx.kind_has_trait(1, Traits::IS_TERMINATOR));
}
