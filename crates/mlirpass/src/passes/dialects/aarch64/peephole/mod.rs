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

use functable::Executor;
use mlircontext::OpId;

use crate::{Pass, PassError, PassRewriter};

use consts::{merge_consts, zero_operands};
use flags::{and_into_cmp, csel_inc_to_csinc, cset_add_to_cinc, cset_branch, cset_retest, merge_flags, merge_flags_across, sink_sub_into_cmp, sub_with_cmp};
use mem::{frame_base_fold, pair_loads, post_index, uniform_entry_args};

/// aarch64 的窥孔优化
#[derive(Clone, Copy, Default)]
pub struct Aarch64Peephole;

impl Aarch64Peephole {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for Aarch64Peephole {
    fn name(&self) -> &str {
        "aarch64-peephole"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let funcs: Vec<OpId> = rw.ssa().op(op).preorder().filter(|&o| rw.ssa().op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
        // 各步是 #[inline(never)] 的独立函数：每步只在这里调一次，全内联进 run 时单个函数 97 KB，拖慢 mliruno 自身的 release 编译
        let (bits, branches) = (rw.behaviors().bits(), rw.behaviors().branch());
        for f in funcs {
            let Some(&region) = rw.ssa().op(f).regions().first() else { continue };
            merge_consts(rw, region, bits);
            zero_operands(rw, region);
            and_into_cmp(rw, region);
            sink_sub_into_cmp(rw, region);
            sub_with_cmp(rw, region);
            post_index(rw, region);
            // 帧对象上的整块读写（成块存储、16 字节的读）不经选指令的地址折叠：基址折回 sp_in（FRAMEOFF 的一部分）
            uniform_entry_args(rw, region, branches);
            frame_base_fold(rw, region);
            pair_loads(rw, region);
            merge_flags(rw, region);
            merge_flags_across(rw, region);
            cset_add_to_cinc(rw, region);
            cset_branch(rw, region);
            cset_retest(rw, region);
            csel_inc_to_csinc(rw, region);
        }
        Ok(())
    }
}
