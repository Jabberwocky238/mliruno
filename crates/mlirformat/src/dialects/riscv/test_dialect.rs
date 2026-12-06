//! riscv 方言整体（mod.rs）的单元测试。参考编码来自 llvm-mc -triple=riscv64 -mattr=+m（不开松弛）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, FunctionType, IntoStatic, Op, RegionId, Type};

use super::*;
use crate::dialects::func::{FuncDialect, FuncOp};
use crate::{At, Dialects, SsaCfg, Target, parse, parse_asm, parse_mc, print, print_asm, print_mc};

/// riscv 方言（加上装函数体用的 func 方言）
fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(Riscv::default());
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    d.add(f);
    d
}

/// 整段编码的字节（不许剩 fixup）
fn mc_bytes(ds: &Dialects, ctx: &Context, ssa: &SsaCfg<'_>, r: RegionId) -> Vec<u8> {
    let out = print_mc(ds, ctx, ssa, r).unwrap();
    assert!(out.fixups().is_empty(), "{:?}", out.fixups());
    out.into_parts().0
}

fn words(ws: &[u32]) -> Vec<u8> {
    ws.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// 用 `fill` 填一个 `func.func @f` 的函数体：先在草稿里填一遍，得到入口块的 live-in 类型作为函数签名
fn in_func(ssa: &mut SsaCfg<'static>, fill: impl Fn(&mut SsaCfg<'static>, RegionId)) -> RegionId {
    let mut draft = SsaCfg::new();
    let dr = draft.create_region();
    fill(&mut draft, dr);
    let inputs = draft.args(draft.blocks(dr)[0]).iter().map(|&v| draft.value_type(v).clone().into_static()).collect();
    let func = FuncOp {
        sym_name: "f".into(),
        function_type: Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results: Vec::new() })),
        ..FuncOp::default()
    };
    let top = ssa.top();
    let op = ssa.create("func.func", func.state());
    ssa.insert(op, At::End(top));
    let r = ssa.region(op, 0);
    fill(ssa, r);
    r
}

/// IR 文字里第一个 func.func 的函数体
fn func_body(ssa: &SsaCfg<'_>) -> RegionId {
    ssa.region(ssa.first_op(ssa.top()).unwrap(), 0)
}

#[test]
fn registered() {
    let ds = dialects();
    let k = ds.kind_of("riscv.addi").unwrap();
    // 别名共用助记符：`li`、`mv`、`nop` 都落到 addi
    for m in ["li", "mv", "nop"] {
        assert_eq!(ds.by_mnemonic("riscv", m), [k], "{m}");
    }
    assert_eq!(ds.by_word("riscv", 0x0000_0013).collect::<Vec<_>>(), [k]);
    // jalr 与 jr 同一编码族：rd 为 x0 的掩码更细，先试 jr
    let (jr, jalr) = (ds.kind_of("riscv.jr").unwrap(), ds.kind_of("riscv.jalr").unwrap());
    assert_eq!(ds.by_word("riscv", 0x0000_8067).collect::<Vec<_>>(), [jr, jalr]);
    assert_eq!(ds.by_word("riscv", 0x0000_0053).count(), 0); // 浮点还没有
}

/// 汇编 → SsaCfg → 机器码（与 llvm-mc 逐字节一致）/ 汇编 / IR 文字 → 读回
#[test]
fn round_trip() {
    let src = "add a0, a1, a2\nneg a3, a0\naddw a4, a3, a0\nmul a5, a4, a3\nmulhsu a6, a5, a4\nremuw a7, a6, a5\n\
               sltz t0, a7\nsgtz t1, t0\nsnez t2, t1\naddi s0, t2, -16\nli s1, 5\nmv s2, s1\nnop\nnot s3, s2\nseqz s4, s3\n\
               sext.w s5, s4\nzext.b s6, s5\nslli s7, s6, 63\nsraiw s8, s7, 31\nlb s9, -8(sp)\nld ra, 8(sp)\nlwu s10, 0(s9)\n\
               sd ra, 8(sp)\nsb s10, 0(s9)\nlui s11, 74565\nauipc t3, 1\njalr t3\njalr t0, 8(t3)\njal 2048\n\
               ecall\nebreak\nfence rw, rw\nfence\nfence.i\n";
    let expect = words(&[
        0x00C5_8533, 0x40A0_06B3, 0x00A6_873B, 0x02D7_07B3, 0x02E7_A833, 0x02F8_78BB, 0x0008_A2B3, 0x0050_2333, 0x0060_33B3,
        0xFF03_8413, 0x0050_0493, 0x0004_8913, 0x0000_0013, 0xFFF9_4993, 0x0019_BA13, 0x000A_0A9B, 0x0FFA_FB13, 0x03FB_1B93,
        0x41FB_DC1B, 0xFF81_0C83, 0x0081_3083, 0x000C_ED03, 0x0011_3423, 0x01AC_8023, 0x1234_5DB7, 0x0000_1E17, 0x000E_00E7,
        0x008E_02E7, 0x0010_00EF, 0x0000_0073, 0x0010_0073, 0x0330_000F, 0x0FF0_000F, 0x0000_100F,
    ]);
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        parse_asm(&ds, "riscv", &ctx, s, r, src).unwrap();
    });
    let entry = ssa.blocks(r)[0];
    let ops: Vec<_> = ssa.block_ops(entry).collect();
    // 数据流：neg 读的 a0 是 add 的结果
    assert_eq!(ssa.get::<Sub>(ops[1]).unwrap().rs2, ssa.result(ops[0], 0));
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(print_asm(&ds, &ctx, &ssa, r).unwrap(), src);

    let ir = print(&ds, &ctx, &ssa, false);
    assert!(ir.contains("riscv.addi %") && ir.contains("[imm = -16] : !riscv.x<7> -> !riscv.x<8>"), "{ir}");
    let back = parse(&ds, &ctx, &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(print(&ds, &ctx, &back, false), ir);
    let br = func_body(&back);
    assert_eq!(mc_bytes(&ds, &ctx, &back, br), expect);
    assert_eq!(print_asm(&ds, &ctx, &back, br).unwrap(), src);

    // 机器码读回：同样的汇编与字节
    let mut m = SsaCfg::new();
    let mr = in_func(&mut m, |s, r| {
        parse_mc(&ds, "riscv", &ctx, s, r, &expect).unwrap();
    });
    assert_eq!(print_asm(&ds, &ctx, &m, mr).unwrap(), src);
    assert_eq!(mc_bytes(&ds, &ctx, &m, mr), expect);
}

#[test]
fn branches() {
    let src = "\tbeqz a0, .Ldone\n.Lloop:\n\taddi a0, a0, -1\n\taddi a1, a1, 2\n\tblt a1, a2, .Lloop\n\tbnez a0, .Lloop\n\
               .Ldone:\n\tbgeu a0, a1, .Lend\n\tmv a0, a1\n\tcall foo\n\tjalr a2\n\tj .Lend\n.Lend:\n\tret\n";
    let expect = words(&[
        0x0005_0A63, 0xFFF5_0513, 0x0025_8593, 0xFEC5_CCE3, 0xFE05_1AE3, 0x00B5_7C63, 0x0005_8513, 0x0000_0097, 0x0000_80E7,
        0x0006_00E7, 0x0040_006F, 0x0000_8067,
    ]);
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        parse_asm(&ds, "riscv", &ctx, s, r, src).unwrap();
    });
    // blt 之后另开一块：入口、.Lloop、bnez、.Ldone、mv…j、.Lend 共 6 块
    let blocks = ssa.blocks(r).to_vec();
    assert_eq!(blocks.len(), 6);
    let beqz = ssa.get::<Bcond>(ssa.last_op(blocks[0]).unwrap()).unwrap();
    assert_eq!((beqz.cond, beqz.dest, beqz.fall), (0, blocks[3], blocks[1]));
    assert_eq!(beqz.fall_args.len(), ssa.args(blocks[1]).len());

    let (bytes, fixups) = print_mc(&ds, &ctx, &ssa, r).unwrap().into_parts();
    assert_eq!(bytes, expect);
    assert_eq!(fixups.len(), 1);
    assert_eq!((fixups[0].insn, fixups[0].len, &fixups[0].target), (0x1C, 8, &Target::Symbol("foo".into())));
    assert_eq!(crate::Fixups::name(&RiscvFixups, fixups[0].kind), Some("call"));

    let asm = print_asm(&ds, &ctx, &ssa, r).unwrap();
    assert_eq!(
        asm,
        "beqz a0, .LBB3\n.LBB1:\naddi a0, a0, -1\naddi a1, a1, 2\nblt a1, a2, .LBB1\n.LBB2:\nbnez a0, .LBB1\n\
         .LBB3:\nbgeu a0, a1, .LBB5\n.LBB4:\nmv a0, a1\ncall foo\njalr a2\nj .LBB5\n.LBB5:\nret\n"
    );

    let ir = print(&ds, &ctx, &ssa, false);
    let back = parse(&ds, &ctx, &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(print(&ds, &ctx, &back, false), ir);
    assert_eq!(print_mc(&ds, &ctx, &back, func_body(&back)).unwrap().into_parts().0, expect);

    // 机器码读回：call 拆成 auipc + jalr
    let mut m = SsaCfg::new();
    let mr = m.create_region();
    parse_mc(&ds, "riscv", &ctx, &mut m, mr, &expect).unwrap();
    assert_eq!(m.blocks(mr).len(), 6);
    assert_eq!(print_asm(&ds, &ctx, &m, mr).unwrap(), asm.replace("call foo", "auipc ra, 0\njalr ra"));
    assert_eq!(mc_bytes(&ds, &ctx, &m, mr), expect);
}

#[test]
fn branch_errors() {
    let ctx = Context::new();
    let ds = dialects();
    // 越界：条件跳转只有 ±4KB
    let mut src = String::from("beqz a0, .Lfar\n");
    for _ in 0..1100 {
        src.push_str("nop\n");
    }
    src.push_str(".Lfar:\nret\n");
    let mut ssa = SsaCfg::new();
    let r = ssa.create_region();
    parse_asm(&ds, "riscv", &ctx, &mut ssa, r, &src).unwrap();
    assert!(print_mc(&ds, &ctx, &ssa, r).is_err());
}

#[test]
fn symbols() {
    let src = "lui a0, %hi(foo)\naddi a0, a0, %lo(foo+8)\nlw a1, %lo(foo)(a0)\nsw a1, %lo(foo)(a0)\nauipc a2, %pcrel_hi(bar)\n\
               jalr ra, %lo(foo)(a2)\njal baz\njal t0, baz-4\n";
    let expect = words(&[0x0000_0537, 0x0005_0513, 0x0005_2583, 0x00B5_2023, 0x0000_0617, 0x0006_00E7, 0x0000_00EF, 0x0000_02EF]);
    let kinds = ["hi20", "lo12_i", "lo12_i", "lo12_s", "pcrel_hi20", "lo12_i", "jal", "jal"];
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        parse_asm(&ds, "riscv", &ctx, s, r, src).unwrap();
    });
    let (bytes, fixups) = print_mc(&ds, &ctx, &ssa, r).unwrap().into_parts();
    assert_eq!(bytes, expect);
    assert_eq!(fixups.len(), kinds.len());
    for (i, f) in fixups.iter().enumerate() {
        assert_eq!(f.insn, 4 * i, "{f:?}");
        assert_eq!(crate::Fixups::name(&RiscvFixups, f.kind), Some(kinds[i]), "{f:?}");
        let sym = match i {
            4 => "bar",
            6 | 7 => "baz",
            _ => "foo",
        };
        assert_eq!(f.target, Target::Symbol(sym.into()));
        assert_eq!(f.addend, [0, 8, 0, 0, 0, 0, 0, -4][i]);
    }
    let printed = src;
    assert_eq!(print_asm(&ds, &ctx, &ssa, r).unwrap(), printed);

    let ir = print(&ds, &ctx, &ssa, false);
    assert!(ir.contains("riscv.lui @foo : -> !riscv.x<10>"), "{ir}");
    let back = parse(&ds, &ctx, &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(print(&ds, &ctx, &back, false), ir);
    assert_eq!(print_asm(&ds, &ctx, &back, func_body(&back)).unwrap(), printed);

    // 机器码读回只能得到数
    let mut m = SsaCfg::new();
    let mr = m.create_region();
    parse_mc(&ds, "riscv", &ctx, &mut m, mr, &expect[..8]).unwrap();
    assert_eq!(print_asm(&ds, &ctx, &m, mr).unwrap(), "lui a0, 0\nmv a0, a0\n");
}
