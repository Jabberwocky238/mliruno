//! pass 层建常量（12.17.4-2）：新建常量挂在改 IR 的句柄上；常量查询是 mlirformat 的 [`ConstQuery`]。所有 pass 只经这两个操作 trait，不各写一份。

use mlircontext::{Attr, AttrData, Op, Ty, TypeData, ValueId};
use mlirformat::dialects::{arith, llvm};
use mlircontext::{At, StaticSingleAssignment};

/// 常量查询在数据层（mlirformat），这里只取个短路径
pub(crate) use mlirformat::ConstQuery;

/// 改 IR 的句柄（[`crate::Rewriter`]、转换用的 `Build`）上新建常量
pub(crate) trait IrBuild<'a> {
    /// 读 IR
    fn ir(&self) -> &StaticSingleAssignment<'_>;

    /// 在 `at` 处新建单结果 op `t`，返回它的结果
    fn new_value<T: Op>(&mut self, t: &T, at: At) -> ValueId;

    /// `arith.constant k : index`
    fn index_const(&mut self, k: i64, at: At) -> ValueId {
        self.new_value(&arith::Constant { value: Attribute::index(k), result: Ty::INDEX, ..Default::default() }, at)
    }

    /// `arith.constant k : i<w>`（`i1` 写成 `true` / `false`）
    fn int_const(&mut self, w: u32, k: i64, at: At) -> ValueId {
        let ty = Type::int(w);
        self.new_value(&arith::Constant { value: Attribute::integer(i128::from(k), ty.clone()), result: self.ir().cfg().interners().legacy_ty(&ty), ..Default::default() }, at)
    }

    /// `llvm.mlir.constant`：`w` 位整数常量，值取位模式 `v` 的低 `w` 位，按有符号写；`i1` 写成 `true` / `false`
    /// （各 pass 建 llvm 整数常量只经这一处）
    fn llvm_const_bits(&mut self, w: u32, v: u64, at: At) -> ValueId {
        let ty = Type::int(w);
        let low = if w >= 64 { v } else { v & ((1u64 << w) - 1) };
        let value = if w == 1 {
            AttrData::Bool(low & 1 == 1)
        } else {
            let signed = if w >= 64 { low as i64 } else { ((low << (64 - w)) as i64) >> (64 - w) };
            Attribute::of_int(i128::from(signed), ty.clone())
        };
        self.new_value(&llvm::ConstantOp { value, res: self.ir().cfg().interners().legacy_ty(&ty), ..Default::default() }, at)
    }
}

impl<'a> IrBuild<'a> for crate::Rewriter<'_, 'a> {
    fn ir(&self) -> &StaticSingleAssignment<'_> {
        self.ssa()
    }

    fn new_value<T: Op>(&mut self, t: &T, at: At) -> ValueId {
        let o = self.create_at(t, at);
        self.ssa().op(o).result(0)
    }
}
