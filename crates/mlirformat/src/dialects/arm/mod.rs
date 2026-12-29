//! arm 方言：上游 MLIR 的 `arm_neon`、`arm_sve`、`arm_sme` 三个方言合并而成（SPEC 6.5「目标即方言」）。
//!
//! - 属于 A 类（纯 IR 的目标专用 op）：只有 IR 文字形式，没有汇编 / 机器码；输出前须在上游选指令成 `aarch64` 方言的机器指令。
//!   机器指令在 `aarch64` 方言，与本方言分开。
//! - op 名把上游的方言名并进来：`arm_neon.intr.smull` → `arm.neon.intr.smull`，`arm_sve.*` → `arm.sve.*`，
//!   `arm_sme.*` → `arm.sme.*`；属性同理（`#arm_sme.layout<..>` → `#arm.sme.layout<..>`）。Rust 类型名带 `Neon` / `Sve` / `Sme` 前缀。
//! - 上游只为降到 llvm 而设的 `*.intr.*` 包装 op（没有自定义格式的那些）不迁：mliruno 不经 llvm 中转。
//!   `arm.neon.intr.*` 与 `arm.sve.intr.bfmmla` 名字里虽带 `intr`，却是有格式的正式 op，照迁。
//! - 注册：`ArmDialect::all()`（`dialect!(Arm)`）全部注册；也可 `default()` 后按 `register_neon` / `register_sve` / `register_sme` 分组注册。

use crate::mlir;

mod attrs;
pub use attrs::{CombiningKind, TileSliceLayout, TypeSize};

#[mlir::dialect(
    "arm",
    attrs(
        CombiningKind,
        TileSliceLayout,
        TypeSize
    )
)]
pub struct ArmDialect;

impl ArmDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Arm)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        let mut d = Self::default();
        d.register_neon().register_sve().register_sme();
        d
    }

    /// 注册 NEON（上游 `arm_neon`） 的 op
    pub fn register_neon(&mut self) -> &mut Self {
        use crate::Dialect as _;
        self.register_op::<NeonBfmmlaOp>();
        self.register_op::<NeonSmmlaOp>();
        self.register_op::<NeonUmmlaOp>();
        self.register_op::<NeonUsmmlaOp>();
        self.register_op::<NeonSmullOp>();
        self.register_op::<NeonSdotOp>();
        self.register_op::<Neon2dSdotOp>();
        self
    }

    /// 注册 SVE（上游 `arm_sve`） 的 op
    pub fn register_sve(&mut self) -> &mut Self {
        use crate::Dialect as _;
        self.register_op::<SveConvertFromSvboolOp>();
        self.register_op::<SveConvertToSvboolOp>();
        self.register_op::<SveDupqLaneOp>();
        self.register_op::<SvePselOp>();
        self.register_op::<SveMaskedAddFOp>();
        self.register_op::<SveMaskedAddIOp>();
        self.register_op::<SveMaskedSubFOp>();
        self.register_op::<SveMaskedSubIOp>();
        self.register_op::<SveMaskedMulFOp>();
        self.register_op::<SveMaskedMulIOp>();
        self.register_op::<SveMaskedDivFOp>();
        self.register_op::<SveMaskedDivISOp>();
        self.register_op::<SveMaskedDivIUOp>();
        self.register_op::<SveSdotOp>();
        self.register_op::<SveUdotOp>();
        self.register_op::<SveSmmlaOp>();
        self.register_op::<SveUmmlaOp>();
        self.register_op::<SveUsmmlaOp>();
        self.register_op::<SveBfmmlaOp>();
        self.register_op::<SveZipX2Op>();
        self.register_op::<SveZipX4Op>();
        self
    }

    /// 注册 SME（上游 `arm_sme`） 的 op
    pub fn register_sme(&mut self) -> &mut Self {
        use crate::Dialect as _;
        self.register_op::<SmeCopyTileOp>();
        self.register_op::<SmeExtractTileSliceOp>();
        self.register_op::<SmeGetTileOp>();
        self.register_op::<SmeInsertTileSliceOp>();
        self.register_op::<SmeLoadTileSliceOp>();
        self.register_op::<SmeStoreTileSliceOp>();
        self.register_op::<SmeOuterProductOp>();
        self.register_op::<SmeFmopa2wayOp>();
        self.register_op::<SmeFmops2wayOp>();
        self.register_op::<SmeSmopa2wayOp>();
        self.register_op::<SmeSmops2wayOp>();
        self.register_op::<SmeUmopa2wayOp>();
        self.register_op::<SmeUmops2wayOp>();
        self.register_op::<SmeSmopa4wayOp>();
        self.register_op::<SmeSmops4wayOp>();
        self.register_op::<SmeUmopa4wayOp>();
        self.register_op::<SmeUmops4wayOp>();
        self.register_op::<SmeSumopa4wayOp>();
        self.register_op::<SmeSumops4wayOp>();
        self.register_op::<SmeUsmopa4wayOp>();
        self.register_op::<SmeUsmops4wayOp>();
        self.register_op::<SmeStreamingVlOp>();
        self.register_op::<SmeTileLoadOp>();
        self.register_op::<SmeTileStoreOp>();
        self.register_op::<SmeZeroOp>();
        self
    }
}

mod neon;
mod sme;
mod sve;

pub use neon::*;
pub use sme::*;
pub use sve::*;

#[cfg(test)]
mod test_dialect;
