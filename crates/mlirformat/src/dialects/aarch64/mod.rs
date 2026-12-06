//! aarch64 方言（SPEC 6.7）：一个 op 一个文件，按编码形式划分。
//!
//! 寄存器放在值的类型上（[`Gpr`]）。每个 op 实现 `IRParse`/`IRPrint`、`AsmParse`/`AsmPrint`、
//! `MCParse`/`MCPrint`，并在 [`Aarch64`] 里按能力登记；整段读写用 `mlirformat::{parse_asm, print_asm,
//! parse_mc, print_mc}`，op 经注册表的助记符表 / 判定表 / 稠密编号查找。

mod add_imm;
mod adds_imm;
mod addsub_imm;
mod common;
mod reg;
mod sub_imm;
mod subs_imm;
#[cfg(test)]
mod test_util;

use mlircontext::Dialect;

use crate::{DialectRegistry, OpTable};

pub use add_imm::AddImm;
pub use adds_imm::AddsImm;
pub use reg::{Gpr, Nzcv};
pub use sub_imm::SubImm;
pub use subs_imm::SubsImm;

/// aarch64 方言：注册了本方言全部 op 的注册表。
#[derive(Debug)]
pub struct Aarch64 {
    ops: OpTable,
}

impl Dialect for Aarch64 {
    const NAMESPACE: &str = "aarch64";
}

impl DialectRegistry for Aarch64 {
    fn ops(&self) -> &OpTable {
        &self.ops
    }

    fn ops_mut(&mut self) -> &mut OpTable {
        &mut self.ops
    }
}

impl Default for Aarch64 {
    fn default() -> Self {
        let mut d = Self { ops: OpTable::new() };
        d.register_op::<AddImm>();
        d.register_asm::<AddImm>();
        d.register_mc::<AddImm>();
        d.register_op::<AddsImm>();
        d.register_asm::<AddsImm>();
        d.register_mc::<AddsImm>();
        d.register_op::<SubImm>();
        d.register_asm::<SubImm>();
        d.register_mc::<SubImm>();
        d.register_op::<SubsImm>();
        d.register_asm::<SubsImm>();
        d.register_mc::<SubsImm>();
        d
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::{Context, Op};

    use super::*;
    use crate::{parse_asm, parse_mc, print, print_asm, print_mc, At, Dialects, SsaCfg};

    /// aarch64 方言加进方言集合
    fn dialects() -> Dialects {
        let mut d = Dialects::new();
        d.add(Aarch64::default());
        d
    }

    #[test]
    fn registered() {
        let d = Aarch64::default();
        assert_eq!(d.lookup("aarch64.add_imm").map(|o| o.name()), Some("add_imm"));
        assert!(d.lookup("arith.add_imm").is_none());
        let ds = dialects();
        let k = ds.kind_of("aarch64.add_imm").unwrap();
        assert_eq!(ds.by_mnemonic("aarch64", "mov"), &[k]);
        assert_eq!(ds.by_word("aarch64", 0x9100_4020).collect::<alloc::vec::Vec<_>>(), [k]);
        assert_eq!(ds.by_word("aarch64", 0xD65F_03C0).count(), 0); // ret 还没有
    }

    /// 玩法演示：汇编 → SsaCfg（IR）→ 机器码 / 汇编 / IR 文字；机器码 → SsaCfg。
    #[test]
    fn walkthrough() {
        let ctx = Context::new();
        let ds = dialects();

        // 1. 读汇编。x1 还没有值 → 作为块参数引入；第二条读 x0 → 连到第一条的结果
        let src = "add x0, x1, #16\n\
                   add x2, x0, #1, lsl #12   // x2 = x0 + 4096\n\
                   mov sp, x2\n";
        let mut ssa = SsaCfg::new();
        let top = ssa.top();
        let ops = parse_asm(&ds, "aarch64", &ctx, &mut ssa, top, src).unwrap();
        assert_eq!(ops.len(), 3);
        assert_eq!(ssa.args(top).len(), 1); // 只有 x1 是 live-in
        let second = ssa.get::<AddImm>(ops[1]).unwrap();
        assert_eq!(second.rn, ssa.result(ops[0], 0)); // SSA 数据流：x0 的值来自第一条
        assert_eq!(ssa.op(ops[0]).kind(), ds.kind_of("aarch64.add_imm")); // 建 op 时已记下注册编号

        // 2. 出机器码：与 llvm-mc 逐字节一致
        let mc = print_mc(&ds, &ctx, &ssa, top).unwrap();
        assert_eq!(mc, [0x20, 0x40, 0x00, 0x91, 0x02, 0x04, 0x40, 0x91, 0x5f, 0x00, 0x00, 0x91]);

        // 3. 出汇编：首选形式（注释不保留）
        assert_eq!(print_asm(&ds, &ctx, &ssa, top).unwrap(), "add x0, x1, #16\nadd x2, x0, #1, lsl #12\nmov sp, x2\n");

        // 4. 出 IR 文字：寄存器写在类型上
        let ir = print(&ds, &ctx, &ssa, false);
        std::println!("{ir}");
        assert!(ir.contains("aarch64.add_imm %0, 1, lsl 12 : !aarch64.x<0> -> !aarch64.x<2>"), "{ir}");

        // 5. 机器码读回来：同样的 IR 结构
        let mut back = SsaCfg::new();
        let btop = back.top();
        parse_mc(&ds, "aarch64", &ctx, &mut back, btop, &mc).unwrap();
        assert_eq!(print_mc(&ds, &ctx, &back, btop).unwrap(), mc);
        assert_eq!(print(&ds, &ctx, &back, false), ir);
    }

    /// 寄存器分配：结果先是虚拟寄存器，编不出机器码；把结果值的类型改成物理寄存器后就能编。
    #[test]
    fn register_allocation() {
        let ctx = Context::new();
        let ds = dialects();
        let mut ssa = SsaCfg::new();
        let top = ssa.top();
        let x1 = ssa.add_arg(top, Gpr::x(1).into(), None);
        let add = ssa.create("aarch64.add_imm", AddImm { rn: x1, rd: Gpr { wide: true, num: None }, imm12: 16, ..AddImm::default() }.state());
        ssa.insert(add, At::End(top));
        assert!(print_mc(&ds, &ctx, &ssa, top).is_err());

        let result = ssa.result(add, 0);
        ssa.set_value_type(result, Gpr::x(0).into()); // op 的属性不动
        assert_eq!(print_mc(&ds, &ctx, &ssa, top).unwrap(), [0x20, 0x40, 0x00, 0x91]);
        assert_eq!(print_asm(&ds, &ctx, &ssa, top).unwrap(), "add x0, x1, #16\n");
    }

    #[test]
    fn unknown_instructions() {
        let ctx = Context::new();
        let ds = dialects();
        let mut ssa = SsaCfg::new();
        let top = ssa.top();
        assert!(parse_asm(&ds, "aarch64", &ctx, &mut ssa, top, "frob x0").is_err());
        assert!(parse_mc(&ds, "aarch64", &ctx, &mut ssa, top, &0xD65F_03C0u32.to_le_bytes()).is_err());
    }
}
