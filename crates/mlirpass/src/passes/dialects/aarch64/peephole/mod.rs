//! `Aarch64Peephole`（`aarch64-peephole`）：选指令之后、扩展消除与调度之前，aarch64 机器方言上的窥孔优化。
//!
//! - 常量（[`consts`]）：同一块里物化同一个立即数（值与类型都相同）的，后面的改用前面的那份；
//! - 访存（[`mem`]）：分配前合成后变址、相邻读合成 `ldp`、帧对象基址折回 `sp_in`；
//! - 标志位（[`flags`]）：同一块里同一个比较（同 op、同操作数、同属性，结果有 NZCV）又做一次、中间没有别的写标志的
//!   op 时，后面的改用前面的标志（选指令给每个使用者重发比较，同 LLVM 的 `cmp; csel; csel`）；减法与比较合成 `subs`；
//!   `cset` 并进分支、`cinc`、`csinc`。
//!
//! 只替换类型相同的值（虚拟寄存器换虚拟寄存器），不碰物理寄存器。

mod consts;
mod flags;
mod mem;

use alloc::vec::Vec;

use mlirformat::{Exec, SsaCfg};
use mlircontext::OpId;

use crate::behaviors::BitsTable;
use crate::{BranchTable, Pass, PassCx, PassError};

use consts::{merge_consts, zero_operands};
use flags::{and_into_cmp, csel_inc_to_csinc, cset_add_to_cinc, cset_branch, cset_retest, merge_flags, merge_flags_across, sink_sub_into_cmp, sub_with_cmp};
use mem::{frame_base_fold, pair_loads, post_index, uniform_entry_args};

/// aarch64 的窥孔优化
pub struct Aarch64Peephole {
    exp: Exp,
    /// 常量物化（行为 `Bits` 的常量值）
    table: BitsTable,
    branches: BranchTable,
}

/// 试验开关（验证中，默认关；SPEC 12.18.1：建 pass 时读一次）
struct Exp {
    zrop: bool,
    subscmp: bool,
    frameoff: bool,
    prepair: bool,
    csetrt: bool,
    csinc: bool,
}

impl Exp {
    fn read() -> Self {
        let on = |k: &str| std::env::var_os(k).is_some();
        Self {
            zrop: on("MLIRUNO_EXP_ZROP"),
            subscmp: on("MLIRUNO_EXP_SUBSCMP"),
            frameoff: on("MLIRUNO_EXP_FRAMEOFF"),
            prepair: on("MLIRUNO_EXP_PREPAIR"),
            csetrt: on("MLIRUNO_EXP_CSETRT"),
            csinc: on("MLIRUNO_EXP_CSINC"),
        }
    }
}

impl Aarch64Peephole {
    pub fn new() -> Self {
        Self { exp: Exp::read(), table: BitsTable::aarch64(), branches: BranchTable::machine() }
    }
}

impl Default for Aarch64Peephole {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for Aarch64Peephole {
    fn name(&self) -> &str {
        "aarch64-peephole"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
        // 各步是 #[inline(never)] 的独立函数：每步只在这里调一次，全内联进 run 时单个函数 97 KB，拖慢 mliruno 自身的 release 编译
        let (table, branches) = (&self.table, &self.branches);
        for f in funcs {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            merge_consts(ssa, region, table);
            // 试验开关（验证中，默认关）
            if self.exp.zrop {
                zero_operands(ssa, region);
            }
            and_into_cmp(ssa, region, cx.dialects());
            sink_sub_into_cmp(ssa, region, cx.dialects());
            // 试验开关（验证中，默认关）
            if self.exp.subscmp {
                sub_with_cmp(ssa, region, cx.dialects());
            }
            post_index(ssa, region, cx.dialects());
            // 试验开关（验证中，默认关）
            // 帧对象上的整块读写（成块存储、16 字节的读）不经选指令的地址折叠：基址折回 sp_in（FRAMEOFF 的一部分）
            if self.exp.frameoff {
                uniform_entry_args(ssa, region, branches);
                frame_base_fold(ssa, region, cx.dialects());
            }
            if self.exp.prepair {
                pair_loads(ssa, region, cx.dialects(), cx.ctx());
            }
            merge_flags(ssa, region);
            merge_flags_across(ssa, region, cx.dialects(), cx.ctx());
            cset_add_to_cinc(ssa, region, cx.dialects());
            cset_branch(ssa, region, cx.dialects());
            // 试验开关（验证中，默认关）
            if self.exp.csetrt {
                cset_retest(ssa, region, cx.dialects());
            }
            // 试验开关（验证中，默认关）
            if self.exp.csinc {
                csel_inc_to_csinc(ssa, region, cx.dialects());
            }
        }
        Ok(())
    }
}
