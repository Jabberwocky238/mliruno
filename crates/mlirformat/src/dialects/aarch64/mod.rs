//! aarch64 方言（SPEC 6.7）：一个 op 一个文件，按编码形式划分。
//!
//! 寄存器放在值的类型上（[`Gpr`]）；单条指令的编码 / 解码 / 汇编读写写在各 op 文件里。
//! 接入 `MCPrint` 等格式 trait 的方式待 mc 签名定下后再做。

mod add_imm;
mod error;
mod reg;

use mlircontext::Dialect;

use crate::{DialectRegistry, OpTable};

pub use add_imm::AddImm;
pub use error::EncodeError;
pub use reg::Gpr;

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
        d
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::{Context, Op};

    use super::*;
    use crate::{print, At, Dialects, SsaCfg};

    #[test]
    fn registered() {
        let d = Aarch64::default();
        assert_eq!(d.lookup("aarch64.add_imm").map(|o| o.name()), Some("add_imm"));
        assert!(d.lookup("arith.add_imm").is_none());
    }

    /// 玩法演示：建 op → 读 IR 文字 → 结构化 op → 寄存器分配（只改值的类型）→ 机器码 / 汇编 → 打印 IR 文字。
    #[test]
    fn walkthrough() {
        // 1. 上下文与方言集合
        let ctx = Context::new();
        let mut dialects = Dialects::new();
        dialects.add(Aarch64::default());

        // 2. 用结构体建 op：Default + 字段赋值，经 Op::state 写回成通用 Operation。
        //    x1 暂由顶层块参数充当（func 方言还没写好，所以打印时它没有名字）；结果寄存器先用虚拟的 !aarch64.x
        let mut ssa = SsaCfg::new();
        let top = ssa.top();
        let x1 = ssa.add_arg(top, Gpr::x(1).into(), None);
        let built = AddImm { rn: x1, rd: Gpr { wide: true, num: None }, imm12: 16, ..AddImm::default() };
        let add = ssa.create("aarch64.add_imm", built.state());
        ssa.insert(add, At::End(top));

        // 3. 取回结构化的 AddImm（TryFrom<&Operation>）：rn 是操作数值，rd 是结果寄存器类型
        let op = ssa.get::<AddImm>(add).unwrap();
        assert_eq!((op.rn, op.imm12, op.lsl12), (x1, 16, false));

        // 4. 结果还是虚拟寄存器：编不出机器码
        let (rd, rn) = op.regs(&ssa).unwrap();
        assert_eq!((rd, rn), (Gpr { wide: true, num: None }, Gpr::x(1)));
        assert_eq!(op.encode(rd, rn), Err(EncodeError::Virtual));

        // 5. "寄存器分配"：只把结果值的类型改成 x0，op 的属性不动
        let result = ssa.result(add, 0);
        ssa.set_value_type(result, Gpr::x(0).into());

        // 6. 重新取回结构体，现在能编码、能出汇编
        let op = ssa.get::<AddImm>(add).unwrap();
        let (rd, rn) = op.regs(&ssa).unwrap();
        assert_eq!(op.encode(rd, rn), Ok(0x9100_4020)); // llvm-mc: add x0, x1, #16
        assert_eq!(op.asm_print(rd, rn).as_deref(), Some("add x0, x1, #16"));

        // 7. 打印 IR 文字（custom 形式）：分配结果体现在类型上
        let text = print(&dialects, &ctx, &ssa, false);
        std::println!("{text}");
        assert!(text.contains("= aarch64.add_imm %"), "{text}");
        assert!(text.contains(", 16 : !aarch64.x<1> -> !aarch64.x<0>"), "{text}");

        // 8. 机器码反解：一个 32 位字 → 立即数部分 + 寄存器
        let (back, rd, rn) = AddImm::decode(0x9100_4020).unwrap();
        assert_eq!((back.imm12, rd, rn), (16, Gpr::x(0), Gpr::x(1)));
    }

    /// custom 形式里的 `lsl 12`
    #[test]
    fn ir_text_lsl12() {
        let ctx = Context::new();
        let mut dialects = Dialects::new();
        dialects.add(Aarch64::default());
        let mut ssa = SsaCfg::new();
        let top = ssa.top();
        let x1 = ssa.add_arg(top, Gpr::x(1).into(), None);
        let add = ssa.create("aarch64.add_imm", AddImm { rn: x1, rd: Gpr::x(0), imm12: 1, lsl12: true, ..AddImm::default() }.state());
        ssa.insert(add, At::End(top));
        let text = print(&dialects, &ctx, &ssa, false);
        assert!(text.contains(", 1, lsl 12 : !aarch64.x<1> -> !aarch64.x<0>"), "{text}");
    }
}
