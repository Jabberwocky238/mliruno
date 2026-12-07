//! riscv 方言整体（mod.rs）的单元测试。参考编码来自 llvm-mc -triple=riscv64 -mattr=+m（不开松弛）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, FunctionType, IntoStatic, Op, RegionId, Type};

use super::*;
use crate::dialects::func::{FuncDialect, FuncOp};
use crate::{At, Dialects, SsaCfg, Target};

/// riscv 方言（加上装函数体用的 func 方言）
fn dialects() -> Dialects {
    let mut rv = Riscv::default();
    rv.register_zba().register_zbb().register_zbs().register_zicond();
    dialects_with(rv)
}

/// 注册了 C 扩展的方言
fn dialects_c() -> Dialects {
    let mut rv = Riscv::default();
    rv.register_c();
    dialects_with(rv)
}

/// 给定配置的 riscv 方言（加上 func 方言）
fn dialects_with(rv: Riscv) -> Dialects {
    let mut d = Dialects::new();
    d.add(rv);
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    d.add(f);
    d
}

/// 整段编码的字节（不许剩 fixup）
fn mc_bytes(ds: &Dialects, ctx: &Context, ssa: &SsaCfg<'_>, r: RegionId) -> Vec<u8> {
    let out = ds.print_mc(ctx, ssa, r).unwrap();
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
    let inputs = draft.block(draft.region_ref(dr).blocks()[0]).args().iter().map(|&v| draft.value(v).ty().clone().into_static()).collect();
    let func = FuncOp {
        sym_name: "f".into(),
        function_type: Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results: Vec::new() })),
        ..FuncOp::default()
    };
    let top = ssa.top();
    let op = ssa.create("func.func", func.state());
    ssa.op_mut(op).insert(At::End(top));
    let r = ssa.op_ref(op).region(0);
    fill(ssa, r);
    r
}

/// IR 文字里第一个 func.func 的函数体
fn func_body(ssa: &SsaCfg<'_>) -> RegionId {
    ssa.op_ref(ssa.block(ssa.top()).first_op().unwrap()).region(0)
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
    // 压缩指令：C 扩展没注册时 16 位编码找不到 op；注册了各是单独的 op
    assert_eq!(ds.by_word("riscv", 0x0001).count(), 0);
    assert!(ds.kind_of("riscv.c_j").is_none());
    let c = dialects_c();
    // c.nop 的编码也落在 c.addi 的掩码里（rd = 0 是 HINT，c.addi 读时拒绝），c.nop 先试
    assert_eq!(c.by_word("riscv", 0x0001).next(), c.kind_of("riscv.c_nop"));
    assert_eq!(c.by_word("riscv", 0xA001).collect::<Vec<_>>(), [c.kind_of("riscv.c_j").unwrap()]);
    assert_eq!(c.by_word("riscv", 0xC001).collect::<Vec<_>>(), [c.kind_of("riscv.c_bcond").unwrap()]);
    // fsgnj.s 与它的别名 fmv.s 同一个 op；fgt.s 读成 flt.s
    assert_eq!(ds.by_mnemonic("riscv", "fmv.s"), [ds.kind_of("riscv.fsgnj_s").unwrap()]);
    assert_eq!(ds.by_mnemonic("riscv", "fgt.s"), [ds.kind_of("riscv.flt_s").unwrap()]);
    assert_eq!(ds.by_mnemonic("riscv", "amoadd.w.aqrl"), [ds.kind_of("riscv.amoadd_w").unwrap()]);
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
        ds.parse_asm("riscv", &ctx, s, r, src).unwrap();
    });
    let entry = ssa.region_ref(r).blocks()[0];
    let ops: Vec<_> = ssa.block(entry).ops().collect();
    // 数据流：neg 读的 a0 是 add 的结果
    assert_eq!(ssa.op_ref(ops[1]).get::<Sub>().unwrap().rs2, ssa.op_ref(ops[0]).result(0));
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    assert!(ir.contains("riscv.addi %") && ir.contains("[imm = -16] : !riscv.x<7> -> !riscv.x<8>"), "{ir}");
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);
    let br = func_body(&back);
    assert_eq!(mc_bytes(&ds, &ctx, &back, br), expect);
    assert_eq!(ds.print_asm(&ctx, &back, br).unwrap(), src);

    // 机器码读回：同样的汇编与字节
    let mut m = SsaCfg::new();
    let mr = in_func(&mut m, |s, r| {
        ds.parse_mc("riscv", &ctx, s, r, &expect).unwrap();
    });
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), src);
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
        ds.parse_asm("riscv", &ctx, s, r, src).unwrap();
    });
    // blt 之后另开一块：入口、.Lloop、bnez、.Ldone、mv…j、.Lend 共 6 块
    let blocks = ssa.region_ref(r).blocks().to_vec();
    assert_eq!(blocks.len(), 6);
    let beqz = ssa.op_ref(ssa.block(blocks[0]).last_op().unwrap()).get::<Bcond>().unwrap();
    assert_eq!((beqz.cond, beqz.dest, beqz.fall), (0, blocks[3], blocks[1]));
    assert_eq!(beqz.fall_args.len(), ssa.block(blocks[1]).args().len());

    let (bytes, fixups) = ds.print_mc(&ctx, &ssa, r).unwrap().into_parts();
    assert_eq!(bytes, expect);
    assert_eq!(fixups.len(), 1);
    assert_eq!((fixups[0].insn, fixups[0].len, &fixups[0].target), (0x1C, 8, &Target::Symbol("foo".into())));
    assert_eq!(crate::Fixups::name(&RiscvFixups, fixups[0].kind), Some("call"));

    let asm = ds.print_asm(&ctx, &ssa, r).unwrap();
    assert_eq!(
        asm,
        "beqz a0, .LBB3\n.LBB1:\naddi a0, a0, -1\naddi a1, a1, 2\nblt a1, a2, .LBB1\n.LBB2:\nbnez a0, .LBB1\n\
         .LBB3:\nbgeu a0, a1, .LBB5\n.LBB4:\nmv a0, a1\ncall foo\njalr a2\nj .LBB5\n.LBB5:\nret\n"
    );

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);
    assert_eq!(ds.print_mc(&ctx, &back, func_body(&back)).unwrap().into_parts().0, expect);

    // 机器码读回：call 拆成 auipc + jalr
    let mut m = SsaCfg::new();
    let mr = m.create_region();
    ds.parse_mc("riscv", &ctx, &mut m, mr, &expect).unwrap();
    assert_eq!(m.region_ref(mr).blocks().len(), 6);
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), asm.replace("call foo", "auipc ra, 0\njalr ra"));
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
    ds.parse_asm("riscv", &ctx, &mut ssa, r, &src).unwrap();
    assert!(ds.print_mc(&ctx, &ssa, r).is_err());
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
        ds.parse_asm("riscv", &ctx, s, r, src).unwrap();
    });
    let (bytes, fixups) = ds.print_mc(&ctx, &ssa, r).unwrap().into_parts();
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
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), printed);

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    assert!(ir.contains("riscv.lui @foo : -> !riscv.x<10>"), "{ir}");
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);
    assert_eq!(ds.print_asm(&ctx, &back, func_body(&back)).unwrap(), printed);

    // 机器码读回只能得到数
    let mut m = SsaCfg::new();
    let mr = m.create_region();
    ds.parse_mc("riscv", &ctx, &mut m, mr, &expect[..8]).unwrap();
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), "lui a0, 0\nmv a0, a0\n");
}

/// F / D / A 扩展：汇编 → 机器码（与 llvm-mc -mattr=+m,+a,+f,+d 逐字节一致）/ IR 文字 / 机器码读回
#[test]
fn fp_atomic() {
    let src = "flw fa0, 8(a1)\nfld fa1, -16(sp)\nfadd.s fa2, fa0, fa0\nfmul.d fa3, fa1, fa1, rtz\nfmadd.d fa4, fa3, fa1, fa1\n\
               fcvt.d.s fa5, fa2\nfcvt.w.d a2, fa5, rtz\nfcvt.d.w fa6, a2\nfmv.d ft0, fa6\nfneg.s ft1, fa2\nfgt.d a3, fa5, fa4\n\
               fclass.d a4, ft0\nfmv.x.d a5, ft0\nfmv.w.x ft2, a5\nfsd ft0, 0(a0)\nfsw ft2, 4(a0)\nlr.d.aq a6, (a0)\n\
               sc.d.rl a7, a6, (a0)\namoadd.w.aqrl t0, a7, (a0)\namomaxu.d zero, t0, (a0)\n";
    // llvm-mc 打印的写法：fgt 换成源对调的 flt
    let printed = src.replace("fgt.d a3, fa5, fa4", "flt.d a3, fa4, fa5");
    let expect = words(&[
        0x0085_A507, 0xFF01_3587, 0x00A5_7653, 0x12B5_96D3, 0x5AB6_F743, 0x4206_07D3, 0xC207_9653, 0xD206_0853, 0x2308_0053,
        0x20C6_10D3, 0xA2F7_16D3, 0xE200_1753, 0xE200_07D3, 0xF007_8153, 0x0005_3027, 0x0025_2227, 0x1405_382F, 0x1B05_38AF,
        0x0715_22AF, 0xE055_302F,
    ]);
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, src).unwrap();
    });
    let entry = ssa.region_ref(r).blocks()[0];
    let ops: Vec<_> = ssa.block(entry).ops().collect();
    // 数据流：fadd.s 两个源都是 flw 的结果；fcvt.w.d 的结果（通用寄存器）进 fcvt.d.w
    let fadd = ssa.op_ref(ops[2]).get::<FaddS>().unwrap();
    assert_eq!((fadd.rs1, fadd.rs2, fadd.rm), (ssa.op_ref(ops[0]).result(0), ssa.op_ref(ops[0]).result(0), Rm(7)));
    assert_eq!(ssa.op_ref(ops[7]).get::<FcvtDW>().unwrap().rs1, ssa.op_ref(ops[6]).result(0));
    let flt = ssa.op_ref(ops[10]).get::<FltD>().unwrap();
    assert_eq!((flt.rs1, flt.rs2), (ssa.op_ref(ops[4]).result(0), ssa.op_ref(ops[5]).result(0)));
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), printed);

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    assert!(ir.contains("[rm = 1] : !riscv.f<11>, !riscv.f<11> -> !riscv.f<13>"), "{ir}");
    assert!(ir.contains("riscv.lr_d %") && ir.contains("[aq = 1] : !riscv.x<10> -> !riscv.x<16>"), "{ir}");
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);
    let br = func_body(&back);
    assert_eq!(mc_bytes(&ds, &ctx, &back, br), expect);

    let mut m = SsaCfg::new();
    let mr = in_func(&mut m, |s, r| {
        ds.parse_mc("riscv", &ctx, s, r, &expect).unwrap();
    });
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), printed);
    assert_eq!(mc_bytes(&ds, &ctx, &m, mr), expect);
    // 保留的舍入模式 5 读不进来
    let mut bad = SsaCfg::new();
    let br = bad.create_region();
    assert!(ds.parse_mc("riscv", &ctx, &mut bad, br, &words(&[0x00A5_5653])).is_err());
}

/// `tail`：auipc t1 + jr t1，终结 op，fixup `call`
#[test]
fn tail_call() {
    let src = "addi a0, a0, 1\ntail foo\n";
    let expect = words(&[0x0015_0513, 0x0000_0317, 0x0003_0067]);
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, src).unwrap();
    });
    let (bytes, fixups) = ds.print_mc(&ctx, &ssa, r).unwrap().into_parts();
    assert_eq!(bytes, expect);
    assert_eq!(fixups.len(), 1);
    assert_eq!((fixups[0].insn, fixups[0].len, &fixups[0].target), (4, 8, &Target::Symbol("foo".into())));
    assert_eq!(crate::Fixups::name(&RiscvFixups, fixups[0].kind), Some("call"));
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    assert!(ir.contains("riscv.tail @foo : -> ()"), "{ir}");
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);

    // 机器码读回：两条指令
    let mut m = SsaCfg::new();
    let mr = m.create_region();
    ds.parse_mc("riscv", &ctx, &mut m, mr, &expect).unwrap();
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), "addi a0, a0, 1\nauipc t1, 0\njr t1\n");
    // tail 后面不能落空
    let mut bad = SsaCfg::new();
    let br = bad.create_region();
    assert!(ds.parse_asm("riscv", &ctx, &mut bad, br, "tail 16\n").is_err());
}

/// C 扩展：方言开了 C 时能压缩的自动压缩，16 / 32 位混排读回；压缩跳转是单独的 op。
/// 参考：llvm-mc -mattr=+m,+a,+f,+d,+c,-relax -filetype=obj
#[test]
fn compressed() {
    let src = "\tc.beqz a0, .Ldone\n.Lloop:\n\taddi a0, a0, -1\n\tadd a1, a1, a2\n\tc.bnez a0, .Lloop\n\
               .Ldone:\n\taddi a0, a1, 100\n\tc.j .Lend\n.Lend:\n\tret\n";
    let expect: &[u8] = &[0x01, 0xC5, 0x7D, 0x15, 0xB2, 0x95, 0x75, 0xFD, 0x13, 0x85, 0x45, 0x06, 0x09, 0xA0, 0x82, 0x80];
    let ctx = Context::new();
    let ds = dialects_c();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, src).unwrap();
    });
    let blocks = ssa.region_ref(r).blocks().to_vec();
    assert_eq!(blocks.len(), 4);
    let beqz = ssa.op_ref(ssa.block(blocks[0]).last_op().unwrap()).get::<CBcond>().unwrap();
    assert_eq!((beqz.cond, beqz.dest, beqz.fall), (0, blocks[2], blocks[1]));
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);

    let asm = "c.beqz a0, .LBB2\n.LBB1:\naddi a0, a0, -1\nadd a1, a1, a2\nc.bnez a0, .LBB1\n\
               .LBB2:\naddi a0, a1, 100\nc.j .LBB3\n.LBB3:\nret\n";
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), asm);

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);
    assert_eq!(mc_bytes(&ds, &ctx, &back, func_body(&back)), expect);

    // 机器码读回：16 / 32 位混排
    let mut m = SsaCfg::new();
    let mr = m.create_region();
    ds.parse_mc("riscv", &ctx, &mut m, mr, expect).unwrap();
    assert_eq!(m.region_ref(mr).blocks().len(), 4);
    // 16 位的读成各自的压缩 op
    let casm = "c.beqz a0, .LBB2\n.LBB1:\nc.addi a0, -1\nc.add a1, a2\nc.bnez a0, .LBB1\n\
                .LBB2:\naddi a0, a1, 100\nc.j .LBB3\n.LBB3:\nc.jr ra\n";
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), casm);
    assert_eq!(mc_bytes(&ds, &ctx, &m, mr), expect);

    // 没注册 C：压缩跳转编不出，16 位机器码读不进
    let plain = dialects();
    assert!(plain.print_mc(&ctx, &ssa, r).is_err());
    let mut m = SsaCfg::new();
    let mr = m.create_region();
    assert!(plain.parse_mc("riscv", &ctx, &mut m, mr, expect).is_err());

    // 射程：c.beqz ±256B，超出报错
    let far = alloc::format!("\tc.beqz a0, .Lfar\n{}.Lfar:\n\tret\n", "\taddi a0, a1, 100\n".repeat(64));
    let mut f = SsaCfg::new();
    let fr = in_func(&mut f, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, &far).unwrap();
    });
    assert!(ds.print_mc(&ctx, &f, fr).is_err());
}

/// `%pcrel_lo` 同 LLVM：引用挂在配对 `auipc` 前的指令标签（不开块）；IR 里是 auipc 的结果值；
/// fixup 目标换算成 auipc 的偏移（mlirtarget 在那里生成局部标签）。
/// 参考：llvm-mc -mattr=+m,-relax -filetype=obj（重定位 PCREL_LO12_I/S 指向 .Lpcrel_hiN = auipc 所在偏移）
#[test]
fn pcrel_lo() {
    let src = ".Lpcrel_hi0:\n\tauipc a0, %pcrel_hi(g)\n\taddi a0, a0, %pcrel_lo(.Lpcrel_hi0)\n.Lpcrel_hi1:\n\tauipc a1, %pcrel_hi(h+8)\n\
               \tld a2, %pcrel_lo(.Lpcrel_hi1)(a1)\n\tsd a2, %pcrel_lo(.Lpcrel_hi1)(a1)\n\tret\n";
    let expect = words(&[0x0000_0517, 0x0005_0513, 0x0000_0597, 0x0005_B603, 0x00C5_B023, 0x0000_8067]);
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, src).unwrap();
    });
    assert_eq!(ssa.region_ref(r).blocks().len(), 1, "指令标签不开块");
    let ops: Vec<_> = ssa.block(ssa.region_ref(r).blocks()[0]).ops().collect();
    let addi = ssa.op_ref(ops[1]).get::<Addi>().unwrap();
    assert_eq!(addi.imm, Lo12::PcrelLo(ssa.op_ref(ops[0]).result(0)));

    let check_mc = |ssa: &SsaCfg<'_>, r: RegionId| {
        let (bytes, fixups) = ds.print_mc(&ctx, ssa, r).unwrap().into_parts();
        assert_eq!(bytes, expect);
        let got: Vec<_> = fixups.iter().map(|f| (f.insn, crate::Fixups::name(&RiscvFixups, f.kind).unwrap(), f.target.clone(), f.addend)).collect();
        assert_eq!(
            got,
            [
                (0, "pcrel_hi20", Target::Symbol("g".into()), 0),
                (4, "pcrel_lo12_i", Target::Here(0), 0),
                (8, "pcrel_hi20", Target::Symbol("h".into()), 8),
                (12, "pcrel_lo12_i", Target::Here(8), 0),
                (16, "pcrel_lo12_s", Target::Here(8), 0),
            ]
        );
    };
    check_mc(&ssa, r);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src.replace('\t', ""));

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    assert!(ir.contains("pcrel_lo("), "{ir}");
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);
    check_mc(&back, func_body(&back));

    // 标签要先定义、标在 auipc 上；指令标签不能作跳转目标
    for bad in [
        "\taddi a0, a0, %pcrel_lo(.L0)\n.L0:\n\tauipc a0, %pcrel_hi(g)\n",
        ".L0:\n\tlui a0, %hi(g)\n\taddi a0, a0, %pcrel_lo(.L0)\n",
        ".L0:\n\tauipc a0, %pcrel_hi(g)\n\taddi a0, a0, %pcrel_lo(.L0)\n\tj .L0\n",
        "\tauipc a0, %pcrel_hi(g)\n\taddi a0, a0, %pcrel_lo(.L0)\n.L0:\n",
    ] {
        let mut s = SsaCfg::new();
        let r = s.create_region();
        assert!(ds.parse_asm("riscv", &ctx, &mut s, r, bad).is_err(), "{bad}");
    }
}

/// 隐式读写（同 LLVM MIR 的 `implicit` / `implicit-def`）：`call` 读 a0、写 a0 / fa0，`ret` 读 a0；
/// IR 往返保留，汇编与机器码不受影响
#[test]
fn implicit_operands() {
    let src = "li a0, 5\ncall foo\nret\n";
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, src).unwrap();
    });
    let plain = ds.print_mc(&ctx, &ssa, r).unwrap().into_parts().0;
    let ops: Vec<_> = ssa.block(ssa.region_ref(r).blocks()[0]).ops().collect();
    let a0 = ssa.op_ref(ops[0]).result(0);

    // call 换成带隐式读写的
    let call = Call {
        target: Symbol { name: "foo".into(), addend: 0 },
        implicit_uses: alloc::vec![a0],
        implicit_defs: alloc::vec![AnyReg::X(Gpr::x(10)), AnyReg::F(Fpr::f(10))],
    };
    let c = ssa.create("riscv.call", call.state());
    ssa.op_mut(c).insert(At::Before(ops[1]));
    let new = ssa.op_ref(c).result(0);
    ssa.value_mut(ssa.op_ref(ops[1]).result(0)).replace_all_uses(new);
    ssa.op_mut(ops[1]).erase();
    assert_eq!(ssa.op_ref(c).get::<Call>().as_ref(), Some(&call));
    // ret 读调用返回的 a0
    let ret = ssa.op_ref(ops[2]).get::<Jr>().unwrap();
    let ret = Jr { implicit_uses: alloc::vec![ssa.op_ref(c).result(1)], ..ret };
    let j = ssa.create("riscv.jr", ret.state());
    ssa.op_mut(j).insert(At::Before(ops[2]));
    ssa.op_mut(ops[2]).erase();
    assert_eq!(ssa.op_ref(j).get::<Jr>().as_ref(), Some(&ret));

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    assert!(ir.contains("riscv.call @foo implicit(") && ir.contains("-> !riscv.x<1>, !riscv.x<10>, !riscv.f<10>"), "{ir}");
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);

    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);
    assert_eq!(ds.print_mc(&ctx, &ssa, r).unwrap().into_parts().0, plain);

    // 隐式写须为物理寄存器
    let bad = ir.replace("!riscv.x<1>, !riscv.x<10>, !riscv.f<10>", "!riscv.x<1>, !riscv.x, !riscv.f<10>");
    assert!(ds.parse(&ctx, &bad, &moremath::ThreadSingle).is_err());
}

/// RV32（`Riscv::rv32` + C / Zba / Zbb / Zbs 的 RV32 注册）：整段汇编编码逐字节同 llvm-mc
/// （-triple=riscv32 -mattr=+c,+f,+zba,+zbb,+zbs -show-encoding）；机器码读回得到压缩 op；
/// RV64 独有的 op 读不进；RV32 独有的 CSR 名（`cycleh`、`mstatush`）认得；`jal foo` 压成 `c.jal`，fixup `rvc_jump`
#[test]
fn rv32() {
    let asm = "slli a0, a0, 31\nsrli s0, s0, 3\nsrai a1, a1, 7\nslli a0, a1, 31\nflw fa0, 8(a1)\nfsw fa0, 8(sp)\nflw fa1, 4(sp)\nlw a0, 4(a1)\nsw a0, 4(sp)\njal 2046\njal t0, 8\naddi a0, a0, 1\nsh1add a0, a1, a2\nrev8 a0, a1\nzext.h a0, a1\nrori a0, a1, 31\nbseti a0, a1, 31\nbexti a0, a1, 3\ncsrr a0, mstatus\nrdcycleh a0\ncsrw mstatush, a1\n";
    let expect: &[u8] = &[0x7E, 0x05, 0x0D, 0x80, 0x9D, 0x85, 0x13, 0x95, 0xF5, 0x01, 0x88, 0x65, 0x2A, 0xE4, 0x92, 0x65, 0xC8, 0x41, 0x2A, 0xC2, 0xFD, 0x2F, 0xEF, 0x02, 0x80, 0x00, 0x05, 0x05, 0x33, 0xA5, 0xC5, 0x20, 0x13, 0xD5, 0x85, 0x69, 0x33, 0xC5, 0x05, 0x08, 0x13, 0xD5, 0xF5, 0x61, 0x13, 0x95, 0xF5, 0x29, 0x13, 0xD5, 0x35, 0x48, 0x73, 0x25, 0x00, 0x30, 0x73, 0x25, 0x00, 0xC8, 0x73, 0x90, 0x05, 0x31];
    let ctx = Context::new();
    let mut rv = Riscv::rv32();
    rv.register_c_rv32().register_zba_rv32().register_zbb_rv32().register_zbs_rv32();
    let ds = dialects_with(rv);
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, asm).unwrap();
    });
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), asm);

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(mc_bytes(&ds, &ctx, &back, func_body(&back)), expect);

    // 机器码读回：16 位的是各自的压缩 op（c.jal 与 RV64 的 c.addiw、c.flw 与 c.ld 同编码）
    let casm = "c.slli a0, 31\nc.srli s0, 3\nc.srai a1, 7\nslli a0, a1, 31\nc.flw fa0, 8(a1)\nc.fswsp fa0, 8(sp)\nc.flwsp fa1, 4(sp)\nc.lw a0, 4(a1)\nc.swsp a0, 4(sp)\nc.jal 2046\njal t0, 8\nc.addi a0, 1\nsh1add a0, a1, a2\nrev8 a0, a1\nzext.h a0, a1\nrori a0, a1, 31\nbseti a0, a1, 31\nbexti a0, a1, 3\ncsrr a0, mstatus\nrdcycleh a0\ncsrw mstatush, a1\n";
    let mut m = SsaCfg::new();
    let mr = m.create_region();
    ds.parse_mc("riscv", &ctx, &mut m, mr, expect).unwrap();
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), casm);
    assert_eq!(mc_bytes(&ds, &ctx, &m, mr), expect);

    // RV64 独有的读不进；移位量 32 以上不行
    for bad in ["ld a0, 0(a1)\n", "addiw a0, a0, 1\n", "slli a0, a1, 32\n", "add.uw a0, a1, a2\n", "c.addiw a0, 1\n"] {
        let mut f = SsaCfg::new();
        let fr = f.create_region();
        assert!(ds.parse_asm("riscv", &ctx, &mut f, fr, bad).is_err(), "{bad}");
    }

    // 符号目标：同 llvm-mc 压成 c.jal，fixup rvc_jump
    let mut f = SsaCfg::new();
    let fr = in_func(&mut f, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, "jal foo\n").unwrap();
    });
    let (bytes, fixups) = ds.print_mc(&ctx, &f, fr).unwrap().into_parts();
    assert_eq!(bytes, [0x01, 0x20]);
    let got: Vec<_> = fixups.iter().map(|x| (x.insn, crate::Fixups::name(&RiscvFixups, x.kind).unwrap(), x.target.clone())).collect();
    assert_eq!(got, [(0, "rvc_jump", Target::Symbol("foo".into()))]);
}

/// 立即数可带正号（同 llvm-mc）：`+4(x3)`、`+0x3`
#[test]
fn plus_sign() {
    let src = "lwu x2, +4(x3)\naddi a0, a1, +5\nslli a0, a1, +3\nlui a0, +1\nsrli a0, a1, +0x3\n";
    let expect: &[u8] = &[0x03, 0xE1, 0x41, 0x00, 0x13, 0x85, 0x55, 0x00, 0x13, 0x95, 0x35, 0x00, 0x37, 0x15, 0x00, 0x00, 0x13, 0xD5, 0x35, 0x00];
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, src).unwrap();
    });
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), "lwu sp, 4(gp)\naddi a0, a1, 5\nslli a0, a1, 3\nlui a0, 1\nsrli a0, a1, 3\n");
}

/// Zicsr：整段汇编（含别名）经方言往返，编码逐字节同 llvm-mc（-triple=riscv64 -mattr=+f -show-encoding）
#[test]
fn zicsr() {
    let asm = "csrrw a0, mstatus, a1\ncsrw mstatus, a1\nfscsr a0, a1\nfsrm a1\nfsflags a2\ncsrr a0, mstatus\nfrcsr a0\nfrrm a1\nfrflags a2\nrdcycle a3\nrdtime a4\nrdinstret a5\ncsrs mstatus, a1\ncsrrs a0, mstatus, a1\ncsrc mstatus, a1\ncsrrc a0, mstatus, a1\ncsrrwi a0, mstatus, 5\ncsrwi mstatus, 5\nfsrmi a0, 3\nfsrmi 3\nfsflagsi 1\ncsrsi mstatus, 8\ncsrrsi a0, frm, 1\ncsrci mstatus, 8\ncsrrci a0, mstatus, 8\ncsrr a0, 1984\n";
    let expect: &[u8] = &[0x73, 0x95, 0x05, 0x30, 0x73, 0x90, 0x05, 0x30, 0x73, 0x95, 0x35, 0x00, 0x73, 0x90, 0x25, 0x00, 0x73, 0x10, 0x16, 0x00, 0x73, 0x25, 0x00, 0x30, 0x73, 0x25, 0x30, 0x00, 0xF3, 0x25, 0x20, 0x00, 0x73, 0x26, 0x10, 0x00, 0xF3, 0x26, 0x00, 0xC0, 0x73, 0x27, 0x10, 0xC0, 0xF3, 0x27, 0x20, 0xC0, 0x73, 0xA0, 0x05, 0x30, 0x73, 0xA5, 0x05, 0x30, 0x73, 0xB0, 0x05, 0x30, 0x73, 0xB5, 0x05, 0x30, 0x73, 0xD5, 0x02, 0x30, 0x73, 0xD0, 0x02, 0x30, 0x73, 0xD5, 0x21, 0x00, 0x73, 0xD0, 0x21, 0x00, 0x73, 0xD0, 0x10, 0x00, 0x73, 0x60, 0x04, 0x30, 0x73, 0xE5, 0x20, 0x00, 0x73, 0x70, 0x04, 0x30, 0x73, 0x75, 0x04, 0x30, 0x73, 0x25, 0x00, 0x7C];
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, asm).unwrap();
    });
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), asm);

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    assert!(ir.contains("riscv.csrrwi [csr = 768, uimm = 5] : -> !riscv.x<10>"), "{ir}");
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);
    assert_eq!(mc_bytes(&ds, &ctx, &back, func_body(&back)), expect);

    let mut m = SsaCfg::new();
    let mr = m.create_region();
    ds.parse_mc("riscv", &ctx, &mut m, mr, expect).unwrap();
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), asm);
}

/// 浮点舍入模式寄存器 `frm`（同 LLVM）：`rm = dyn` 的浮点 op 隐式读 `frm` 的当前值，写 `frm` / `fcsr` 的 Zicsr op
/// 隐式写它；静态舍入、只读 `frm`（`frrm`）的不连。汇编与机器码不变，IR 往返保持连接
#[test]
fn frm() {
    let asm = "fadd.s fa0, fa1, fa2\nfsrm a0\nfadd.s fa0, fa1, fa2\nfmul.d fa0, fa1, fa2, rtz\nfrrm a1\nfsrmi 1\nfsqrt.d fa0, fa1\nfscsr a2\nfcvt.w.s a0, fa0\n";
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, asm).unwrap();
    });
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), asm);
    let bytes = mc_bytes(&ds, &ctx, &ssa, r);
    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    for want in [
        "%0 = riscv.fadd_s %arg0, %arg1 implicit(%arg2) : !riscv.f<11>, !riscv.f<12>, !riscv.frm -> !riscv.f<10>",
        "%1:2 = riscv.csrrw %arg3 [csr = 2] : !riscv.x<10> -> !riscv.x<0>, !riscv.frm",
        "%2 = riscv.fadd_s %arg0, %arg1 implicit(%1#1)",
        "%3 = riscv.fmul_d %arg0, %arg1[rm = 1] : !riscv.f<11>, !riscv.f<12> -> !riscv.f<10>",
        "%4 = riscv.csrrs %arg4 [csr = 2] : !riscv.x<0> -> !riscv.x<11>\n",
        "%5:2 = riscv.csrrwi [csr = 2, uimm = 1] : -> !riscv.x<0>, !riscv.frm",
        "%6 = riscv.fsqrt_d %arg0 implicit(%5#1)",
        "%7:2 = riscv.csrrw %arg5 [csr = 3]",
        "%8 = riscv.fcvt_w_s %6 implicit(%7#1)",
    ] {
        assert!(ir.contains(want), "{want}\n{ir}");
    }
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);
    assert_eq!(mc_bytes(&ds, &ctx, &back, func_body(&back)), bytes);

    let mut m = SsaCfg::new();
    let mr = m.create_region();
    ds.parse_mc("riscv", &ctx, &mut m, mr, &bytes).unwrap();
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), asm);
    // 读机器码同样连上：各 op 的 operand 个数（隐式读 frm 的多一个）
    let n: Vec<usize> = m.block(m.region_ref(mr).blocks()[0]).ops().map(|o| m.op_ref(o).operands().len()).collect();
    assert_eq!(n, [3, 1, 3, 2, 1, 0, 2, 1, 2]);
}

/// Zba / Zbb / Zbs / Zicond：整段汇编经方言（解码表）往返，编码逐字节同 llvm-mc
/// （-triple=riscv64 -mattr=+zba,+zbb,+zbs,+zicond -show-encoding）
#[test]
fn bitmanip_zicond() {
    let asm = "add.uw a0, a1, a2\nsh1add a0, a1, a2\nsh2add a0, a1, a2\nsh3add a0, a1, a2\nsh1add.uw a0, a1, a2\nsh2add.uw a0, a1, a2\nsh3add.uw a0, a1, a2\nslli.uw a0, a1, 63\nandn a0, a1, a2\norn a0, a1, a2\nxnor a0, a1, a2\nclz a0, a1\nclzw a0, a1\nctz a0, a1\nctzw a0, a1\ncpop a0, a1\ncpopw a0, a1\nmax a0, a1, a2\nmaxu a0, a1, a2\nmin a0, a1, a2\nminu a0, a1, a2\nsext.b a0, a1\nsext.h a0, a1\nzext.h a0, a1\nrol a0, a1, a2\nrolw a0, a1, a2\nror a0, a1, a2\nrorw a0, a1, a2\nrori a0, a1, 63\nroriw a0, a1, 31\norc.b a0, a1\nrev8 a0, a1\nbclr a0, a1, a2\nbext a0, a1, a2\nbinv a0, a1, a2\nbset a0, a1, a2\nbclri a0, a1, 63\nbexti a0, a1, 63\nbinvi a0, a1, 63\nbseti a0, a1, 63\nczero.eqz a0, a1, a2\nczero.nez a0, a1, a2\n";
    let expect: &[u8] = &[0x3B,0x85,0xC5,0x08, 0x33,0xA5,0xC5,0x20, 0x33,0xC5,0xC5,0x20, 0x33,0xE5,0xC5,0x20, 0x3B,0xA5,0xC5,0x20, 0x3B,0xC5,0xC5,0x20, 0x3B,0xE5,0xC5,0x20, 0x1B,0x95,0xF5,0x0B, 0x33,0xF5,0xC5,0x40, 0x33,0xE5,0xC5,0x40, 0x33,0xC5,0xC5,0x40, 0x13,0x95,0x05,0x60, 0x1B,0x95,0x05,0x60, 0x13,0x95,0x15,0x60, 0x1B,0x95,0x15,0x60, 0x13,0x95,0x25,0x60, 0x1B,0x95,0x25,0x60, 0x33,0xE5,0xC5,0x0A, 0x33,0xF5,0xC5,0x0A, 0x33,0xC5,0xC5,0x0A, 0x33,0xD5,0xC5,0x0A, 0x13,0x95,0x45,0x60, 0x13,0x95,0x55,0x60, 0x3B,0xC5,0x05,0x08, 0x33,0x95,0xC5,0x60, 0x3B,0x95,0xC5,0x60, 0x33,0xD5,0xC5,0x60, 0x3B,0xD5,0xC5,0x60, 0x13,0xD5,0xF5,0x63, 0x1B,0xD5,0xF5,0x61, 0x13,0xD5,0x75,0x28, 0x13,0xD5,0x85,0x6B, 0x33,0x95,0xC5,0x48, 0x33,0xD5,0xC5,0x48, 0x33,0x95,0xC5,0x68, 0x33,0x95,0xC5,0x28, 0x13,0x95,0xF5,0x4B, 0x13,0xD5,0xF5,0x4B, 0x13,0x95,0xF5,0x6B, 0x13,0x95,0xF5,0x2B, 0x33,0xD5,0xC5,0x0E, 0x33,0xF5,0xC5,0x0E];
    let ctx = Context::new();
    let ds = dialects();
    let mut ssa = SsaCfg::new();
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("riscv", &ctx, s, r, asm).unwrap();
    });
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), expect);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), asm);

    let ir = ds.print(&ctx, &ssa, false, &moremath::ThreadSingle);
    let back = ds.parse(&ctx, &ir, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(ds.print(&ctx, &back, false, &moremath::ThreadSingle), ir);

    let mut m = SsaCfg::new();
    let mr = m.create_region();
    ds.parse_mc("riscv", &ctx, &mut m, mr, expect).unwrap();
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), asm);
}
