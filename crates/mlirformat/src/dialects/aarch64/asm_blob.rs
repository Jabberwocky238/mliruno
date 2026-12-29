//! `aarch64.asm_blob`：一段内联汇编整段编好的机器码（同 LLVM：内联汇编对编译器不透明，集成汇编器出字节）。
//!
//! 选指令把模板整段读入、编码（段内的标签与跳转在段内解析），只留字节在 `code`（十六进制）里；
//! 读的寄存器是 `implicit`（物理寄存器的值），写的寄存器是结果 `defs`（物理寄存器类型：约束给的输出在前，
//! 段内另外写到的寄存器与标志 NZCV 在后），寄存器分配据此固定。发射时原样写出字节；汇编里打印成 `.inst`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Context, Interners, Ty, ValueId};

use crate::{Body, mlir};

/// 整段编好的内联汇编
#[mlir::op(
    "aarch64.asm_blob",
    format = "$code (`implicit` `(` $implicit^ `)`)? attr-dict (`:` type($implicit)^)? (`->` type($defs)^)?",
    traits(StrAttr(code), CustomMemAccess)
)]
pub struct AsmBlob {
    /// 机器码（每字节两位十六进制，小端字节序依次排列）
    pub code: Attr,
    /// 读的寄存器（物理寄存器的值）
    pub implicit: Vec<ValueId>,
    /// 写的寄存器（物理寄存器类型）
    pub defs: Vec<Ty>,
}

/// 读写任意内存，且有序（同 volatile：不能删、不能挪、别的访存也不能越过它）：内联汇编对编译器不透明，
/// 没有输出的（`isb` / `dmb` / 自旋提示）也必须留着。原来写成 `traits(ReadsAny, WritesAny)` 时 blob 被当成无副作用删掉了
/// （spin_loop 的 `isb` 没了，环里的读被提出循环）
impl crate::MemAccess for AsmBlob {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<Vec<crate::Access>> {
        let mut r = crate::Access::read_any(crate::AccessResource::Memory);
        let mut w = crate::Access::write_any(crate::AccessResource::Memory);
        r.ordered = true;
        w.ordered = true;
        Some(alloc::vec![r, w])
    }
}

impl AsmBlob {
    /// 字节 `b` 存成 `code`
    pub fn code_attr(itn: &Interners, b: &[u8]) -> Attr {
        let mut s = String::with_capacity(2 * b.len());
        for x in b {
            s.push_str(&format!("{x:02x}"));
        }
        Body::str_attr(itn, &s)
    }

    /// `code` 里的字节
    fn bytes(&self, itn: &Interners) -> Result<Vec<u8>, crate::PrintError> {
        let Some(code) = Body::str(itn, self.code) else { return Err(crate::PrintError::new("aarch64.asm_blob：code 不是字符串")) };
        let s = code.trim();
        if s.len() % 8 != 0 {
            return Err(crate::PrintError::new("aarch64.asm_blob：字节数不是 4 的倍数"));
        }
        (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).map_err(|_| crate::PrintError::new("aarch64.asm_blob：code 不是十六进制"))).collect()
    }
}

// 汇编里每 4 字节一行 `.inst 0x…`；不从汇编 / 机器码读回（读回是逐条指令）
impl<'a> crate::AsmParse<'a> for AsmBlob {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &Context, _ssa: &mut mlircontext::StaticSingleAssignment<'_>, p: &mut crate::AsmCursor<'_>) -> Result<Self, crate::ParseError> {
        p.err("aarch64.asm_blob 不从汇编读入")
    }
}

impl crate::AsmPrint for AsmBlob {
    fn asm_print(&self, _ctx: &Context, ssa: &mlircontext::StaticSingleAssignment<'_>, _p: &crate::AsmPrinter) -> Result<String, crate::PrintError> {
        let b = self.bytes(ssa.cfg().interners())?;
        let lines: Vec<String> = b.chunks(4).map(|w| format!(".inst 0x{:08x}", u32::from_le_bytes([w[0], w[1], w[2], w[3]]))).collect();
        Ok(lines.join("\n"))
    }
}

impl<'a> crate::MCParse<'a> for AsmBlob {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut mlircontext::StaticSingleAssignment<'_>, p: &mut crate::McCursor<'_>) -> Result<Self, crate::ParseError> {
        p.err("aarch64.asm_blob 不从机器码读入")
    }
}

impl crate::MCPrint for AsmBlob {
    fn mc_print(&self, _ctx: &Context, ssa: &mlircontext::StaticSingleAssignment<'_>, out: &mut crate::McOut) -> Result<(), crate::PrintError> {
        out.bytes(&self.bytes(ssa.cfg().interners())?);
        Ok(())
    }
}
