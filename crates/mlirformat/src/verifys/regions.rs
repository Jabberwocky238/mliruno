//! region 形状的约束（上游 `OpDefinition.h` 的 `SingleBlock`、`NoRegionArguments`）。按 ODS 写在 `traits(..)` 里，但要看 region 里的块，
//! 所以在这里；region 按字段次序编号。

use alloc::format;

use mlircontext::{RegionId, StaticSingleAssignment};

use crate::VerifyMsg;

/// `SingleBlock`：每个 region 至多一个块，块非空（带 `NoTerminator` 的可空）
pub struct SingleBlock;

impl SingleBlock {
    pub fn check(ssa: &StaticSingleAssignment<'_>, regions: impl Iterator<Item = RegionId>, no_terminator: bool) -> Result<(), VerifyMsg> {
        for (k, r) in regions.enumerate() {
            let blocks = ssa.region(r).blocks();
            if blocks.len() > 1 {
                return Err(format!("expects region #{k} to have 0 or 1 blocks").into());
            }
            if !no_terminator && blocks.first().is_some_and(|b| ssa.block(*b).first_op().is_none()) {
                return Err("expects a non-empty block".into());
            }
        }
        Ok(())
    }
}

/// `NoRegionArguments`：各 region 的入口块没有参数
pub struct NoRegionArguments;

impl NoRegionArguments {
    pub fn check(ssa: &StaticSingleAssignment<'_>, regions: impl Iterator<Item = RegionId>) -> Result<(), VerifyMsg> {
        for (k, r) in regions.enumerate() {
            if ssa.region(r).blocks().first().is_some_and(|b| !ssa.block(*b).args().is_empty()) {
                return Err(format!("region #{k} should have no arguments").into());
            }
        }
        Ok(())
    }
}
