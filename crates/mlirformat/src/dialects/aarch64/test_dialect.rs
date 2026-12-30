//! aarch64 方言整体（mod.rs） 的单元测试。

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{At, Context, ControlFlowGraph, Fork, Op, RegionId, StaticSingleAssignment, TypeData};

use super::*;
use crate::dialects::func::{FuncDialect, FuncOp};
use crate::{Dialects, Reg};

/// aarch64 方言（加上装函数体用的 func 方言）
fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(Aarch64::default());
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    d.add(f);
    d
}

/// 整段编码的字节
fn mc_bytes(ds: &Dialects, ctx: &Context, ssa: &StaticSingleAssignment<'_>, r: RegionId) -> Vec<u8> {
    let out = ds.print_mc(ctx, ssa, r, 0, 0).unwrap();
    assert!(out.fixups().is_empty(), "{:?}", out.fixups());
    out.into_parts().0
}

/// 用 `fill` 填一个 `func.func @f` 的函数体：先在草稿里填一遍，得到入口块的 live-in 类型作为函数签名
fn in_func(ssa: &mut StaticSingleAssignment<'_>, fill: impl Fn(&mut StaticSingleAssignment<'_>, RegionId)) -> RegionId {
    let mut cfg = ssa.cfg().fork();
    let mut draft = StaticSingleAssignment::new(&mut cfg);
    let dr = draft.create_region();
    fill(&mut draft, dr);
    let inputs = draft.block(draft.region(dr).blocks()[0]).args().iter().map(|&v| draft.value(v).ty()).collect();
    let func = FuncOp {
        sym_name: "f".into(),
        function_type: ssa.ctx().ty(TypeData::Function { inputs, results: Box::default() }),
        ..FuncOp::default()
    };
    let top = ssa.cfg().top();
    let op = ssa.create(func.to_op(ssa.ctx()));
    ssa.op_mut(op).insert(At::End(top));
    let r = ssa.op(op).regions()[0];
    fill(ssa, r);
    r
}

/// IR 文字里第一个 func.func 的函数体
fn func_body(ssa: &StaticSingleAssignment<'_>) -> RegionId {
    ssa.op(ssa.block(ssa.cfg().top()).first_op().unwrap()).regions()[0]
}

#[test]
fn registered() {
    let d = Aarch64::default();
    assert_eq!(d.lookup("aarch64.add_imm").map(|o| o.name), Some("add_imm"));
    assert!(d.lookup("arith.add_imm").is_none());
    let ds = dialects();
    let k = ds.kind_of("aarch64.add_imm").unwrap();
    // 别名共用助记符：`mov` 的候选里有 add_imm、movz、movn、orr_imm、orr_shift，按登记顺序逐个试
    let movs = ds.by_mnemonic("aarch64", "mov");
    for n in ["aarch64.add_imm", "aarch64.movz", "aarch64.movn", "aarch64.orr_imm", "aarch64.orr_shift"] {
        assert!(movs.contains(&ds.kind_of(n).unwrap()), "{n}");
    }
    assert_eq!(ds.by_word("aarch64", 0x9100_4020).collect::<alloc::vec::Vec<_>>(), [k]);
    // 向量 add（`add v0.4s, v1.4s, v2.4s`）
    assert_eq!(ds.by_word("aarch64", 0x4EA2_8420).collect::<alloc::vec::Vec<_>>(), [ds.kind_of("aarch64.add_v").unwrap()]);
}

/// 玩法演示：汇编 → StaticSingleAssignment（IR）→ 机器码 / 汇编 / IR 文字；机器码 → StaticSingleAssignment。
#[test]
fn walkthrough() {
    let ctx = Context::new();
    let ds = dialects();

    // 1. 读汇编。x1 还没有值 → 作为块参数引入；第二条读 x0 → 连到第一条的结果
    let src = "add x0, x1, #16\n\
               add x2, x0, #1, lsl #12   // x2 = x0 + 4096\n\
               mov sp, x2\n";
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    let entry = ssa.region(r).blocks()[0];
    let ops: Vec<_> = ssa.block(entry).ops().collect();
    assert_eq!(ops.len(), 3);
    assert_eq!(ssa.block(entry).args().len(), 1); // 只有 x1 是 live-in
    let second = ssa.op(ops[1]).get::<AddImm>().unwrap();
    assert_eq!(second.rn, ssa.op(ops[0]).results()[0]); // SSA 数据流：x0 的值来自第一条
    assert_eq!(ssa.op(ops[0]).data().kind(), ds.kind_of("aarch64.add_imm")); // 建 op 时已记下注册编号

    // 2. 出机器码：与 llvm-mc 逐字节一致
    let mc = mc_bytes(&ds, &ctx, &ssa, r);
    assert_eq!(mc, [0x20, 0x40, 0x00, 0x91, 0x02, 0x04, 0x40, 0x91, 0x5f, 0x00, 0x00, 0x91]);

    // 3. 出汇编：首选形式（注释不保留）
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), "add x0, x1, #16\nadd x2, x0, #1, lsl #12\nmov sp, x2\n");

    // 4. 出 IR 文字：寄存器写在类型上
    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    assert!(ir.contains("aarch64.add_imm %0, 1, lsl 12 : !aarch64.x<0> -> !aarch64.x<2>"), "{ir}");

    // 5. 机器码读回来：同样的 IR 结构
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut back = StaticSingleAssignment::new(&mut cfg);
    let br = in_func(&mut back, |s, r| {
        ds.parse_mc("aarch64", &ctx, s, r, &mc).unwrap();
    });
    assert_eq!(mc_bytes(&ds, &ctx, &back, br), mc);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
}

/// 寄存器分配：结果先是虚拟寄存器，编不出机器码；把结果值的类型改成物理寄存器后就能编。
#[test]
fn register_allocation() {
    let ctx = Context::new();
    let ds = dialects();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    let top = ssa.region_mut(r).add_block();
    let h_ty = Gpr::x(1).ty(ssa.ctx());
    let x1 = ssa.block_mut(top).add_arg(h_ty, None);
    let add = ssa.create(
        AddImm {
            rn: x1,
            rd: Gpr { wide: true, num: None },
            imm: Lo12::Imm(16),
            ..AddImm::default()
        }
        .to_op(ssa.ctx()),
    );
    ssa.op_mut(add).insert(At::End(top));
    assert!(ds.print_mc(&ctx, &ssa, r, 0, 0).is_err());

    let result = ssa.op(add).results()[0];
    let h_ty = Gpr::x(0).ty(ssa.ctx());
    ssa.value_mut(result).set_ty(h_ty); // op 的属性不动
    assert_eq!(mc_bytes(&ds, &ctx, &ssa, r), [0x20, 0x40, 0x00, 0x91]);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), "add x0, x1, #16\n");
}

/// 同一寄存器按 64 位写、按 32 位读：数据流直接接上，不新增 live-in；读的位宽由 op 决定（SPEC 6.7）
#[test]
fn mixed_width_reads() {
    let ctx = Context::new();
    let ds = dialects();
    let src = "add x20, x1, #1\nadd x21, sp, w20, uxtw #2\nadd w2, w20, #3\nsxtw x3, w20\nccmp w20, #1, #0, eq\nmul x4, x20, x2\n";
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    let ops = ds.parse_asm("aarch64", &ctx, &mut ssa, r, src).unwrap();
    let top = ssa.region(r).blocks()[0];
    // live-in 只有 x1、sp、nzcv，以及 mul 的累加数零寄存器
    assert_eq!(ssa.block(top).args().len(), 4);
    let x20 = ssa.op(ops[0]).results()[0];
    assert_eq!(ssa.op(ops[1]).get::<AddExt>().unwrap().rm, x20);
    assert_eq!(ssa.op(ops[2]).get::<AddImm>().unwrap().rn, x20);
    assert_eq!(ssa.op(ops[3]).get::<Sbfm>().unwrap().rn, x20);
    assert_eq!(ssa.op(ops[4]).get::<CcmpImm>().unwrap().rn, x20);
    // mul x4, x20, x2：x2 按 32 位写过，按 64 位读
    assert_eq!(ssa.op(ops[5]).get::<Madd>().unwrap().rm, ssa.op(ops[2]).results()[0]);
    // 打印时名字的位宽跟 op 走
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);
    let mc = mc_bytes(&ds, &ctx, &ssa, r);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut back = StaticSingleAssignment::new(&mut cfg);
    let br = back.create_region();
    ds.parse_mc("aarch64", &ctx, &mut back, br, &mc).unwrap();
    assert_eq!(back.block(back.region(br).blocks()[0]).args().len(), 4);
    assert_eq!(ds.print_asm(&ctx, &back, br).unwrap(), src);
}

#[test]
fn unknown_instructions() {
    let ctx = Context::new();
    let ds = dialects();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    assert!(ds.parse_asm("aarch64", &ctx, &mut ssa, r, "frob x0").is_err());
    assert!(ds.parse_mc("aarch64", &ctx, &mut ssa, r, &0x4E28_4800u32.to_le_bytes()).is_err()); // aese（加密扩展）还没有
}

/// 每个 op 各一条：汇编 → 包进 `func.func`（读到的未定义寄存器成为函数参数）→ IR 文字 → 读回 → 机器码、IR 都不变
#[test]
fn ir_round_trip() {

    let src = "add x0, x1, #16\nadds x2, x0, #1\nsub sp, sp, #32\ncmp x2, #1\n\
               mov x3, #4660\nmov x4, #-1\nmovk x4, #48879, lsl #16\n\
               and x5, x4, #0xff\nmov w6, #16711935\neor x7, x5, #0x1\ntst x7, #0x3\n\
               sbfx x8, x7, #3, #8\nbfi x8, x5, #4, #8\nlsl x9, x8, #3\nextr x10, x9, x8, #12\n\
               add x11, x10, x9, lsl #2\nadds x12, x11, x10\nneg x13, x12, asr #5\ncmp x13, x12\n\
               and x14, x13, x12, ror #7\nbic x15, x14, x13\nmov x16, x15\nmvn x17, x16\neor x18, x17, x16\n\
               eon x19, x18, x17\ntst x19, x18\nbics x20, x19, x18\n\
               add x21, sp, w20, uxtw #2\nadds x22, x21, w20, sxtb\nsub sp, sp, x22\ncmp sp, x21\n\
               udiv x23, x22, x21\nsdiv x24, x23, x22\nlsl x25, x24, x23\nlsr x26, x25, x24\nasr x27, x26, x25\nror x28, x27, x26\n\
               rbit x0, x1\nrev16 x2, x0\nrev32 x3, x2\nrev x4, x3\nclz x5, x4\ncls x6, x5\n\
               madd x7, x6, x5, x4\nmul x8, x7, x6\nmsub x9, x8, x7, x6\nsmull x10, w9, w8\nsmsubl x11, w10, w9, x8\n\
               umaddl x12, w11, w10, x9\numnegl x13, w12, w11\nsmulh x14, x13, x12\numulh x15, x14, x13\n\
               csel x16, x15, x14, eq\ncset x17, ne\ncinv x18, x17, le\ncneg x19, x18, gt\n\
               ccmp x19, x18, #4, ne\nccmn x19, #5, #8, al\nadc x20, x19, x18\nadcs x21, x20, x19\nngc x22, x21\nsbcs x23, x22, x21\n";
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    let mc = mc_bytes(&ds, &ctx, &ssa, r);
    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    assert!(!ir.contains("UNKNOWN"), "{ir}");

    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    let br = func_body(&back);
    assert_eq!(mc_bytes(&ds, &ctx, &back, br), mc);
    assert_eq!(ds.print_asm(&ctx, &back, br).unwrap(), ds.print_asm(&ctx, &ssa, r).unwrap());
}

/// 多块：标签、条件跳转的落空、块尾补 `fallthrough`、寄存器沿边传播成块参数；`bl foo` 留下符号 fixup。
/// 参考编码来自 llvm-mc -filetype=obj + objdump -dr
#[test]
fn branches() {
    use crate::Target;

    let src = "\tcbz x0, .Ldone\n.Lloop:\n\tsub x0, x0, #1\n\tadd x1, x1, #2\n\ttbnz w1, #3, .Lloop\n\tcbnz x0, .Lloop\n\
               .Ldone:\n\tb.ne .Lend\n\tmov x0, x1\n\tbl foo\n\tblr x2\n.Lend:\n\tret\n";
    let words: [u32; 10] = [0xB400_00A0, 0xD100_0400, 0x9100_0821, 0x371F_FFC1, 0xB5FF_FFA0, 0x5400_0081, 0xAA01_03E0, 0x9400_0000, 0xD63F_0040, 0xD65F_03C0];
    let expect: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    // tbnz、b.ne 之后各开一块：6 块；mov/bl/blr 所在块尾补了 fallthrough
    let blocks = ssa.region(r).blocks().to_vec();
    assert_eq!(blocks.len(), 6);
    assert!(ssa.op(ssa.block(blocks[4]).last_op().unwrap()).get::<Fallthrough>().is_some());
    // 入口的 live-in：x0、x1、x2、nzcv、mov（orr）读的零寄存器，以及 ret 读的 x30（经 .Ldone 一路传上来）
    assert_eq!(ssa.block(blocks[0]).args().len(), 6);
    // 循环头的 x0、x1 来自两个前驱：入口（落空）与循环自身（tbnz / cbnz）
    let cbz = ssa.op(ssa.block(blocks[0]).last_op().unwrap()).get::<Cbz>().unwrap();
    assert_eq!((cbz.dest, cbz.fall), (blocks[3], blocks[1]));
    assert_eq!(cbz.fall_args.len(), ssa.block(blocks[1]).args().len());

    let (bytes, fixups) = ds.print_mc(&ctx, &ssa, r, 0, 0).unwrap().into_parts();
    assert_eq!(bytes, expect);
    assert_eq!(fixups.len(), 1);
    assert_eq!((fixups[0].insn, &fixups[0].target), (0x1C, &Target::Symbol("foo".into())));

    // 环头对齐（16 字节）：最内层环的环头 .LBB1（偏移 4）前补 3 条 nop，之后整体后移 12 字节，fixup 跟着移
    let nop = 0xD503_201Fu32.to_le_bytes();
    // 入口的 cbz 跳过补齐的那段：目标远了 12 字节，imm19（第 5 位起，以 4 字节计）加 3
    let cbz0 = u32::from_le_bytes(expect[..4].try_into().unwrap()) + (3 << 5);
    let mut aligned = cbz0.to_le_bytes().to_vec();
    (0..3).for_each(|_| aligned.extend_from_slice(&nop));
    aligned.extend_from_slice(&expect[4..]);
    let (bytes16, fixups16) = ds.print_mc(&ctx, &ssa, r, 16, 0).unwrap().into_parts();
    assert_eq!(bytes16, aligned);
    assert_eq!(fixups16[0].insn, 0x1C + 12);

    let asm = ds.print_asm(&ctx, &ssa, r).unwrap();
    assert_eq!(
        asm,
        "cbz x0, .LBB3\n.LBB1:\nsub x0, x0, #1\nadd x1, x1, #2\ntbnz w1, #3, .LBB1\n.LBB2:\ncbnz x0, .LBB1\n\
         .LBB3:\nb.ne .LBB5\n.LBB4:\nmov x0, x1\nbl foo\nblr x2\n.LBB5:\nret\n"
    );

    // IR 文字往返：successor 带块参数
    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    assert!(ir.contains("aarch64.cbz"), "{ir}");
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    assert_eq!(ds.print_mc(&ctx, &back, func_body(&back), 0, 0).unwrap().into_parts().0, expect);

    // 机器码读回：块结构相同；bl 不知道符号，读成相对偏移
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut m = StaticSingleAssignment::new(&mut cfg);
    let mr = m.create_region();
    ds.parse_mc("aarch64", &ctx, &mut m, mr, &expect).unwrap();
    assert_eq!(m.region(mr).blocks().len(), 6);
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), asm.replace("bl foo", "bl #0"));
    assert_eq!(mc_bytes(&ds, &ctx, &m, mr), expect);
}

/// 跳转越界、落空目标不是下一块都编不出来
#[test]
fn branch_errors() {
    let ctx = Context::new();
    let ds = dialects();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    assert!(ds.parse_asm("aarch64", &ctx, &mut ssa, r, "b .Lnowhere\n").is_err());
    // tbz 只能跳 ±32KB：中间垫 8192 条指令
    let mut src = String::from("tbz x0, #40, .Lfar\n");
    for _ in 0..8192 {
        src.push_str("add x1, x1, #1\n");
    }
    src.push_str(".Lfar:\nret\n");
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    ds.parse_asm("aarch64", &ctx, &mut ssa, r, &src).unwrap();
    assert!(ds.print_mc(&ctx, &ssa, r, 0, 0).is_err());
    // 把落空目标移到最后：不再是下一块
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    ds.parse_asm("aarch64", &ctx, &mut ssa, r, "cbz x0, .L1\nadd x1, x1, #1\n.L1:\nret\n").unwrap();
    let b1 = ssa.region(r).blocks()[1];
    ssa.block_mut(b1).move_to(r, usize::MAX);
    assert!(ds.print_mc(&ctx, &ssa, r, 0, 0).is_err());
}

/// 符号引用：`adrp` / `adr` / `:lo12:`。字段为 0，每条登记一个 fixup（种类、addend 与 llvm-mc 目标文件的重定位一一对应）。
/// 参考编码来自 llvm-mc -filetype=obj + objdump -dr
#[test]
fn symbols() {
    use crate::Target;

    let src = "adrp x0, foo+16\nadr x1, bar\nadd x0, x0, :lo12:foo+16\nadd w2, w3, :lo12:foo\nadd sp, x1, :lo12:foo\n\
               ldr x0, [x0, :lo12:foo]\nldr w1, [x2, :lo12:foo]\nldrb w1, [sp, :lo12:foo]\nldrsb x1, [x2, :lo12:foo]\n\
               ldrh w1, [x2, :lo12:foo]\nldrsh w1, [x2, :lo12:foo]\nldrsw x1, [x2, :lo12:foo]\nstr x1, [x2, :lo12:foo]\n\
               strb w1, [x2, :lo12:foo]\nstrh wzr, [x2, :lo12:foo]\nstr w1, [x2, :lo12:foo]\n";
    let words: [u32; 16] = [
        0x9000_0000, 0x1000_0001, 0x9100_0000, 0x1100_0062, 0x9100_003F, 0xF940_0000, 0xB940_0041, 0x3940_03E1,
        0x3980_0041, 0x7940_0041, 0x79C0_0041, 0xB980_0041, 0xF900_0041, 0x3900_0041, 0x7900_005F, 0xB900_0041,
    ];
    // 每条的（fixup 种类，符号，addend）；objdump：ADR_PREL_PG_HI21 foo+0x10、ADR_PREL_LO21 bar、ADD_ABS_LO12_NC、LDST{64,32,8,8,16,16,32,64,8,16,32}_ABS_LO12_NC
    let kinds = [
        Aarch64Fixups::ADRP_PAGE21, Aarch64Fixups::ADR_LO21, Aarch64Fixups::ADD_LO12, Aarch64Fixups::ADD_LO12, Aarch64Fixups::ADD_LO12, Aarch64Fixups::LDST64_LO12, Aarch64Fixups::LDST32_LO12, Aarch64Fixups::LDST8_LO12,
        Aarch64Fixups::LDST8_LO12, Aarch64Fixups::LDST16_LO12, Aarch64Fixups::LDST16_LO12, Aarch64Fixups::LDST32_LO12, Aarch64Fixups::LDST64_LO12, Aarch64Fixups::LDST8_LO12, Aarch64Fixups::LDST16_LO12, Aarch64Fixups::LDST32_LO12,
    ];
    let expect: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    let (bytes, fixups) = ds.print_mc(&ctx, &ssa, r, 0, 0).unwrap().into_parts();
    assert_eq!(bytes, expect);
    assert_eq!(fixups.len(), 16);
    for (i, f) in fixups.iter().enumerate() {
        assert_eq!(f.insn, 4 * i, "{f:?}");
        assert_eq!(f.kind, kinds[i], "{f:?}");
        let sym = if i == 1 { "bar" } else { "foo" };
        assert_eq!(f.target, Target::Symbol(sym.into()));
        assert_eq!(f.addend, if i == 0 || i == 2 { 16 } else { 0 });
    }
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);

    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    assert!(ir.contains("aarch64.adrp @foo+16 : -> !aarch64.x<0>"), "{ir}");
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    assert_eq!(ds.print_asm(&ctx, &back, func_body(&back)).unwrap(), src);

    // 机器码读回只能得到数值形式（不知道符号）
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut m = StaticSingleAssignment::new(&mut cfg);
    let mr = m.create_region();
    ds.parse_mc("aarch64", &ctx, &mut m, mr, &expect[..12]).unwrap();
    assert_eq!(ds.print_asm(&ctx, &m, mr).unwrap(), "adrp x0, #0\nadr x1, #0\nadd x0, x0, #0\n");
}

/// `mrs x, nzcv` 读的就是上一条设置标志的结果；`msr nzcv, x` 产生新的标志值，后面的条件指令读它
#[test]
fn nzcv_sysreg() {
    let src = "cmp x0, #1\nmrs x1, NZCV\nmsr NZCV, x2\ncset x3, eq\nmrs x4, TPIDR_EL0\ndmb ish\n";
    let ctx = Context::new();
    let ds = dialects();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    let ops = ds.parse_asm("aarch64", &ctx, &mut ssa, r, src).unwrap();
    let cmp_flags = *ssa.op(ops[0]).data().results().last().unwrap();
    assert_eq!(ssa.op(ops[1]).get::<Mrs>().unwrap().flags, Some(cmp_flags));
    let new_flags = ssa.op(ops[2]).results()[0];
    assert_eq!(ssa.op(ops[3]).get::<Csinc>().unwrap().flags, new_flags);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);
    let mc = mc_bytes(&ds, &ctx, &ssa, r);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut back = StaticSingleAssignment::new(&mut cfg);
    let br = back.create_region();
    ds.parse_mc("aarch64", &ctx, &mut back, br, &mc).unwrap();
    assert_eq!(ds.print_asm(&ctx, &back, br).unwrap(), src);
}

/// 字面量取数 / 预取的符号目标：每条一个 `ld_lo19` fixup（objdump：R_AARCH64_LD_PREL_LO19 foo、bar+0x8、foo、foo）
#[test]
fn literal_symbols() {
    use crate::Target;

    let src = "ldr x0, foo\nldr w1, bar+8\nldrsw x2, foo\nprfm pldl1keep, foo\n";
    let words: [u32; 4] = [0x5800_0000, 0x1800_0001, 0x9800_0002, 0xD800_0000];
    let ctx = Context::new();
    let ds = dialects();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    ds.parse_asm("aarch64", &ctx, &mut ssa, r, src).unwrap();
    let (bytes, fixups) = ds.print_mc(&ctx, &ssa, r, 0, 0).unwrap().into_parts();
    assert_eq!(bytes, words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<_>>());
    let got: Vec<_> = fixups.iter().map(|f| (f.kind, f.target.clone(), f.addend)).collect();
    let sym = |s: &str| Target::Symbol(s.into());
    assert_eq!(got, [(Aarch64Fixups::LD_LO19, sym("foo"), 0), (Aarch64Fixups::LD_LO19, sym("bar"), 8), (Aarch64Fixups::LD_LO19, sym("foo"), 0), (Aarch64Fixups::LD_LO19, sym("foo"), 0)]);
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);
}

/// 标量浮点：fcmp 写 NZCV、fcsel 读 NZCV，fcvt 跨宽度，同一个 v 寄存器先按 d 写再按 s 读（宽度由读它的 op 决定）。
/// 汇编 → IR 文字 → 读回 → 机器码、汇编不变；机器码读回后打印的汇编也不变
#[test]
fn fp_round_trip() {

    let src = "fadd d0, d1, d2\nfmul d3, d0, d1\nfmadd d4, d3, d0, d2\nfcmp d4, d3\nfcsel d5, d4, d3, gt\n\
               fcmpe d5, #0.0\nfcsel d6, d5, d4, mi\nfcvt s7, d6\nfsqrt s8, s7\nfcvt h9, s8\nfabs h10, h9\n\
               fcvt d11, h10\nfneg d12, d11\nfrintm d13, d12\nfmov d14, d13\nfnmsub d15, d14, d13, d12\nfdiv s16, s15, s14\n\
               scvtf d17, x0\nfcvtzs w1, d17\nfmov w2, s16\nfmov d18, x2\nucvtf h19, w1\nfcvtau x3, h19\n\
               str d18, [sp, #-16]!\nldr q20, [sp], #16\nldur h21, [x3, #-2]\nstr s16, [x3, #8]\nldr b22, [x3, #4095]\nfmov d23, #0.50000000\nfadd d24, d23, d23\n";
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    // 入口 live-in：d1、d2、x0、sp（fdiv 按 s 读的 v15、v14 由 fnmsub、fmov 按 d 写过，块内已定义；fcvtzs 写的 w1 与 d1 不同单元）
    assert_eq!(ssa.block(ssa.region(r).blocks()[0]).args().len(), 4);
    let asm = ds.print_asm(&ctx, &ssa, r).unwrap();
    assert_eq!(asm, src);
    let mc = mc_bytes(&ds, &ctx, &ssa, r);

    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    assert!(ir.contains("aarch64.fcsel") && ir.contains("!aarch64.nzcv"), "{ir}");
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    let br = func_body(&back);
    assert_eq!(mc_bytes(&ds, &ctx, &back, br), mc);
    assert_eq!(ds.print_asm(&ctx, &back, br).unwrap(), src);

    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    ds.parse_mc("aarch64", &ctx, &mut ssa, r, &mc).unwrap();
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);
}

/// 访存合并（SPEC 6.9 op 的划分）：缩放 / 不缩放同一 op，`ldur` 写了可缩放的偏移记 `unscaled`；
/// 通用与浮点数据寄存器同一 op；`:lo12:` 符号是偏移字段，`q` 寄存器用 `ldst128_lo12`
#[test]
fn ldst_merged() {
    use crate::Target;

    let src = "ldur x0, [x1, #8]\nldr x2, [x1, #-8]\nldr q0, [x1, :lo12:foo]\nstr d1, [sp, :lo12:bar+8]\nldrb w3, [x1, :lo12:foo]\nstur s2, [x1, #4]\n";
    let printed = "ldur x0, [x1, #8]\nldur x2, [x1, #-8]\nldr q0, [x1, :lo12:foo]\nstr d1, [sp, :lo12:bar+8]\nldrb w3, [x1, :lo12:foo]\nstur s2, [x1, #4]\n";
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    let ops: Vec<_> = ssa.block(ssa.region(r).blocks()[0]).ops().collect();
    assert_eq!(ssa.op(ops[0]).get::<Ldr>().map(|o| (o.offset.clone(), o.unscaled)), Some((Lo12::Imm(8), true)));
    assert_eq!(ssa.op(ops[1]).get::<Ldr>().map(|o| o.unscaled), Some(false));
    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), printed);

    let (bytes, fixups) = ds.print_mc(&ctx, &ssa, r, 0, 0).unwrap().into_parts();
    let got: Vec<_> = fixups.iter().map(|f| (f.kind, f.target.clone(), f.addend)).collect();
    assert_eq!(
        got,
        [
            (Aarch64Fixups::LDST128_LO12, Target::Symbol("foo".into()), 0),
            (Aarch64Fixups::LDST64_LO12, Target::Symbol("bar".into()), 8),
            (Aarch64Fixups::LDST8_LO12, Target::Symbol("foo".into()), 0)
        ]
    );

    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    assert!(ir.contains("[offset = 8] unscaled") && ir.contains("[kind = d, offset = @bar+8]") && ir.contains("[kind = s, offset = 4] unscaled"), "{ir}");
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    assert_eq!(ds.print_mc(&ctx, &back, func_body(&back), 0, 0).unwrap().into_parts().0, bytes);

    // 机器码读回：符号变成 0 偏移，`ldur x0, [x1, #8]` 仍是 ldur
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    ds.parse_mc("aarch64", &ctx, &mut ssa, r, &bytes).unwrap();
    assert_eq!(
        ds.print_asm(&ctx, &ssa, r).unwrap(),
        "ldur x0, [x1, #8]\nldur x2, [x1, #-8]\nldr q0, [x1]\nstr d1, [sp]\nldrb w3, [x1]\nstur s2, [x1, #4]\n"
    );
}

/// 助记符、寄存器名、系统寄存器名不分大小写（同 llvm-mc）；标签名分大小写
#[test]
fn case_insensitive() {
    let ds = dialects();
    let ctx = Context::new();
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = ssa.create_region();
    ds.parse_asm("aarch64", &ctx, &mut ssa, r, "PLBI ASIDE1, X3\nMRS X3, icc_apr_el1\nB Foo\nFoo:\nADD X0, X1, #1\nb foo\nfoo:\nret\n").unwrap();
    let asm = ds.print_asm(&ctx, &ssa, r).unwrap();
    assert!(asm.contains("plbi aside1, x3"), "{asm}");
    assert!(asm.contains("mrs x3, ICC_APR_EL1"), "{asm}");
    assert!(asm.contains("add x0, x1, #1"), "{asm}");
    // `Foo` 与 `foo` 是两个标签
    assert_eq!(ssa.region(r).blocks().len(), 3, "{asm}");
}

/// 隐式读写（同 LLVM MIR 的 `implicit` / `implicit-def`）：`bl` / `blr` 读 x0、写 x0 / d0，`ret` 读 x0；
/// IR 往返保留，汇编与机器码不受影响
#[test]
fn implicit_operands() {
    let src = "mov x0, #5\nbl foo\nblr x17\nret\n";
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    let plain = ds.print_mc(&ctx, &ssa, r, 0, 0).unwrap().into_parts().0;
    let ops: Vec<_> = ssa.block(ssa.region(r).blocks()[0]).ops().collect();
    let x0 = ssa.op(ops[0]).results()[0];

    // bl 换成带隐式读写的
    let bl = Bl {
        implicit_uses: alloc::vec![x0],
        implicit_defs: alloc::vec![DataReg::Gpr(Gpr::x(0)), DataReg::Fpr(Fpr::new(FpSize::D, 0))],
        ..ssa.op(ops[1]).get::<Bl>().unwrap()
    };
    let c = ssa.create(bl.to_op(ssa.ctx()));
    ssa.op_mut(c).insert(At::Before(ops[1]));
    let new = ssa.op(c).results()[0];
    ssa.value_mut(ssa.op(ops[1]).results()[0]).replace_all_uses(new);
    ssa.op_mut(ops[1]).erase();
    assert_eq!(ssa.op(c).get::<Bl>().as_ref(), Some(&bl));
    // blr 读 bl 返回的 x0、写 x0
    let blr = Blr { implicit_uses: alloc::vec![ssa.op(c).results()[1]], implicit_defs: alloc::vec![DataReg::Gpr(Gpr::x(0))], ..ssa.op(ops[2]).get::<Blr>().unwrap() };
    let d = ssa.create(blr.to_op(ssa.ctx()));
    ssa.op_mut(d).insert(At::Before(ops[2]));
    let new = ssa.op(d).results()[0];
    ssa.value_mut(ssa.op(ops[2]).results()[0]).replace_all_uses(new);
    ssa.op_mut(ops[2]).erase();
    assert_eq!(ssa.op(d).get::<Blr>().as_ref(), Some(&blr));
    // ret 读 blr 返回的 x0
    let ret = Ret { implicit: alloc::vec![ssa.op(d).results()[1]], ..ssa.op(ops[3]).get::<Ret>().unwrap() };
    let j = ssa.create(ret.to_op(ssa.ctx()));
    ssa.op_mut(j).insert(At::Before(ops[3]));
    ssa.op_mut(ops[3]).erase();
    assert_eq!(ssa.op(j).get::<Ret>().as_ref(), Some(&ret));

    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    assert!(ir.contains("aarch64.bl @foo implicit(") && ir.contains("-> !aarch64.x<30>, !aarch64.x<0>, !aarch64.d<0>"), "{ir}");
    assert!(ir.contains("aarch64.ret") && ir.contains("implicit("), "{ir}");
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);

    assert_eq!(ds.print_asm(&ctx, &ssa, r).unwrap(), src);
    assert_eq!(ds.print_mc(&ctx, &ssa, r, 0, 0).unwrap().into_parts().0, plain);

    // 隐式写须为物理寄存器
    let bad = ir.replace("!aarch64.x<30>, !aarch64.x<0>, !aarch64.d<0>", "!aarch64.x<30>, !aarch64.x, !aarch64.d<0>");
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &bad).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let root = ssa.block(ssa.cfg().top()).first_op().unwrap();
    assert!(ds.verify((&crate::test_exec(), &ctx), &ssa, root).is_err());
}

/// 调用、尾调用、落地标记、按位测试跳转、落空的 IR 文字：读回再打印不变；改坏一处就读不进
#[test]
fn call_and_branch_ir_text() {
    let ir = r#"module {
  func.func @f(%arg0: !aarch64.x<0>, %arg1: !aarch64.x<16>) {
    %0 = aarch64.bl @g+16 : -> !aarch64.x<30>
    %1:3 = aarch64.bl @g implicit(%arg0) : !aarch64.x<0> -> !aarch64.x<30>, !aarch64.x<0>, !aarch64.d<0>
    %2:2 = aarch64.blr %arg1 implicit(%1#1) : !aarch64.x<16>, !aarch64.x<0> -> !aarch64.x<30>, !aarch64.x<0>
    aarch64.tbz %2#1[bit = 3], ^bb1(%2#1 : !aarch64.x<0>), ^bb2 : !aarch64.x<0>
  ^bb1(%3: !aarch64.x<0>):
    aarch64.tail_b @g implicit(%3) : !aarch64.x<0> -> ()
  ^bb2:
    aarch64.tbnz %arg0[bit = 63], ^bb3, ^bb4 : !aarch64.x<0>
  ^bb3:
    aarch64.tail_br %arg1 implicit(%arg0) : !aarch64.x<16>, !aarch64.x<0> -> ()
  ^bb4:
    aarch64.fallthrough ^bb5(%arg0) : !aarch64.x<0> -> ()
  ^bb5(%4: !aarch64.x<0>):
    %5:3 = aarch64.invoke @g implicit(%4 : !aarch64.x<0>) to ^bb6(%4 : !aarch64.x<0>) unwind ^bb7 : -> !aarch64.x<30>, !aarch64.x<0>, !aarch64.x<1>
  ^bb6(%6: !aarch64.x<0>):
    %7:3 = aarch64.invoke %arg1 to ^bb8 unwind ^bb7 : !aarch64.x<16> -> !aarch64.x<30>, !aarch64.x<0>, !aarch64.x<1>
  ^bb7:
    aarch64.landing_pad @rust_eh_personality catch
    aarch64.fallthrough ^bb8 : -> ()
  ^bb8:
    aarch64.landing_pad @rust_eh_personality
    aarch64.tail_b @g : -> ()
  }
}
"#;
    let mut ds = dialects();
    ds.add(crate::dialect!(Builtin));
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    // 读入、校验、再打印（去掉打印器给块写的前驱注释）
    let read = |src: &str| {
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).map_err(|e| e.to_string())?;
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let root = ssa.block(ssa.cfg().top()).first_op().unwrap();
        ds.verify((&crate::test_exec(), &ctx), &ssa, root).map_err(|e| e.1.to_string())?;
        let text = ds.print((&crate::test_exec(), &ctx), &ssa, false);
        Ok::<_, String>(text.lines().map(|l| l.split("  //").next().unwrap_or(l)).fold(String::new(), |s, l| s + l + "\n"))
    };
    assert_eq!(read(ir).unwrap(), ir);
    for (from, to) in [
        // 隐式写须为物理寄存器
        ("!aarch64.x<30>, !aarch64.x<0>, !aarch64.d<0>", "!aarch64.x<30>, !aarch64.x, !aarch64.d<0>"),
        ("!aarch64.x<30>, !aarch64.x<0>, !aarch64.x<1>", "!aarch64.x<30>, !aarch64.x, !aarch64.x<1>"),
        // 第一个结果须为 x30
        ("@g+16 : -> !aarch64.x<30>", "@g+16 : -> !aarch64.x<29>"),
        ("[bit = 63]", "[bit = 64]"),
        ("landing_pad @rust_eh_personality catch", "landing_pad catch"),
    ] {
        assert!(ir.contains(from));
        assert!(read(&ir.replacen(from, to, 1)).is_err(), "{to}");
    }
}

/// 调用一族读写任意内存、另有不能删的副作用；落地标记只有后者；跳转不碰内存
#[test]
fn call_and_branch_mem_access() {
    use crate::{Access, AccessResource};
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let x = ssa.forward(Gpr::x(16).ty(&ctx));
    let b = ssa.create_block();
    let volatile = Access::write_any(AccessResource::Volatile);
    let call = alloc::vec![Access::read_any(AccessResource::Memory), Access::write_any(AccessResource::Memory), volatile.clone()];
    let callee = PcRel::Offset(8);
    for (op, want) in [
        (Bl { callee: callee.clone(), ..Bl::default() }.to_op(&ctx), call.clone()),
        (Blr { rn: x, ..Blr::default() }.to_op(&ctx), call.clone()),
        (Invoke { rn: Some(x), dest: b, unwind: b, ..Invoke::default() }.to_op(&ctx), call.clone()),
        (TailB { callee, ..TailB::default() }.to_op(&ctx), call.clone()),
        (TailBr { rn: x, ..TailBr::default() }.to_op(&ctx), call),
        (LandingPad { personality: Symbol { name: "p".into(), addend: 0 }, ..LandingPad::default() }.to_op(&ctx), alloc::vec![volatile]),
        (Tbz { rt: x, dest: b, fall: b, ..Tbz::default() }.to_op(&ctx), Vec::new()),
        (Fallthrough { dest: b, ..Fallthrough::default() }.to_op(&ctx), Vec::new()),
    ] {
        let o = ds.create_state(&mut ssa, op, At::End(b));
        assert_eq!(ds.mem_access(&ctx, &ssa, o), Some(want), "{}", ssa.op(o).name());
    }
}

/// 算术、逻辑、位段、宽立即数、取反字节、拼接的 IR 文字：打印成约定的写法，读回后打印、编码都不变；
/// 跨字段的限制（移位量小于位宽、位掩码可编码 ……）由 verify 查，改坏一处就报错
#[test]
fn alu_ir_text() {
    let src = "add x0, x1, #5\nadd x0, x1, #1, lsl #12\nadds x2, x1, #7\nsub w3, w4, #9\nsubs x5, x6, x7, lsl #3\nadd x0, x1, w2, uxtw #2\n\
               and x8, x1, #0xff\nands x9, x8, #0xf0\nbic x10, x1, x0, asr #4\nubfx x3, x10, #4, #8\nbfi x3, x10, #4, #8\n\
               movz x4, #0x12, lsl #16\nmovk x4, #0x34\nrev x5, x4\nextr x6, x5, x4, #7\n";
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    // 值编号不入比对
    let text: String = ir.split('%').enumerate().map(|(i, t)| if i == 0 { t } else { t.trim_start_matches(|c: char| c.is_ascii_alphanumeric()) }).collect();
    for want in [
        "aarch64.add_imm , 5 : !aarch64.x<1> -> !aarch64.x<0>\n",
        "aarch64.add_imm , 1, lsl 12 : !aarch64.x<1> -> !aarch64.x<0>\n",
        "aarch64.adds_imm , 7 : !aarch64.x<1> -> !aarch64.x<2>, !aarch64.nzcv\n",
        "aarch64.sub_imm , 9 : !aarch64.w<4> -> !aarch64.w<3>\n",
        "aarch64.subs_shift ,  [shift = 0, amount = 3] : !aarch64.x<6>, !aarch64.x<7> -> !aarch64.x<5>, !aarch64.nzcv\n",
        " [option = 2, amount = 2] : ",
        "aarch64.and_imm  [imm = 255] : !aarch64.x<1> -> !aarch64.x<8>\n",
        "aarch64.ands_imm  [imm = 240] : !aarch64.x<8> -> !aarch64.x<9>, !aarch64.nzcv\n",
        "aarch64.bic_shift ,  [shift = 2, amount = 4] : ",
        "aarch64.ubfm  [immr = 4, imms = 11] : !aarch64.x<10> -> !aarch64.x<3>\n",
        "aarch64.bfm ,  [immr = 60, imms = 7] : !aarch64.x<3>, !aarch64.x<10> -> !aarch64.x<3>\n",
        "aarch64.movz [imm16 = 18, hw = 1] : -> !aarch64.x<4>\n",
        "aarch64.movk  [imm16 = 52, hw = 0] : !aarch64.x<4> -> !aarch64.x<4>\n",
        "aarch64.rev  : !aarch64.x<4> -> !aarch64.x<5>\n",
        "aarch64.extr ,  [lsb = 7] : !aarch64.x<5>, !aarch64.x<4> -> !aarch64.x<6>\n",
    ] {
        assert!(text.contains(want), "没有 {want}{text}");
    }
    let verify = |ir: &str| {
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
        let s = StaticSingleAssignment::new(&mut cfg);
        ds.verify((&crate::test_exec(), &ctx), &s, s.block(s.cfg().top()).first_op().unwrap()).is_ok()
    };
    assert!(verify(&ir));
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap();
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    assert_eq!(mc_bytes(&ds, &ctx, &back, func_body(&back)), mc_bytes(&ds, &ctx, &ssa, r));

    for (good, bad) in [
        (", 7 :", ", 4096 :"),
        (", 1, lsl 12", ", 5000, lsl 12"),
        ("amount = 3]", "amount = 64]"),
        ("option = 2, amount = 2]", "option = 2, amount = 5]"),
        ("[imm = 255]", "[imm = 0]"),
        ("[shift = 2, amount = 4]", "[shift = 4, amount = 4]"),
        ("imms = 11]", "imms = 64]"),
        ("hw = 1]", "hw = 4]"),
        ("[lsb = 7]", "[lsb = 64]"),
    ] {
        assert!(ir.contains(good), "{good}\n{ir}");
        assert!(!verify(&ir.replace(good, bad)), "改成 {bad} 应当报错");
    }
}

/// 取数存数、预取、按地址取数的 IR 文字：打印成约定的写法，读回后打印、编码都不变；
/// 放不进编码的偏移、扩展方式、数据种类由 verify 报错
#[test]
fn ldst_ir_text() {
    let src = "ldr x0, [x1, #8]\nldur x0, [x1, #8]\nldr w2, [x1, :lo12:foo+4]\nldr q3, [sp, #32]\nldrb w4, [x1, #1]\nldr x5, [x1], #16\nldrsh w6, [x1, #-2]!\n\
               str x0, [x1, #8]\nstr d7, [x1]\nstrb w4, [x1, #3]\nstr w2, [x1, #-4]!\nstrh w4, [x1], #2\n\
               ldp x8, x9, [sp, #16]\nldp w8, w9, [x1], #8\nldpsw x10, x11, [x1, #4]\nstp x8, x9, [sp, #-16]!\nstp w8, w9, [sp]\nstnp x8, x9, [sp, #32]\n\
               ldr x12, [x1, x0, lsl #3]\nldrb w13, [x1, w0, uxtw]\nstr x12, [x1, x0]\nstrh w13, [x1, w0, sxtw #1]\n\
               prfm pldl1keep, [x1, #8]\nprfum pldl1keep, [x1, #8]\nprfm pstl2strm, [x1, x0, lsl #3]\n\
               ldr x14, foo+8\nldrsw x15, #12\nprfm pldl1keep, #-4\n";
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    // 值编号不入比对
    let text: String = ir.split('%').enumerate().map(|(i, t)| if i == 0 { t } else { t.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '#') }).collect();
    for want in [
        "aarch64.ldr  [offset = 8] : !aarch64.x<1> -> !aarch64.x<0>\n",
        "aarch64.ldr  [offset = 8] unscaled : !aarch64.x<1> -> !aarch64.x<0>\n",
        "aarch64.ldr  [offset = @foo+4] : !aarch64.x<1> -> !aarch64.w<2>\n",
        "aarch64.ldrb  [offset = 1] : ",
        "aarch64.ldr_post  [offset = 16] : !aarch64.x<1> -> !aarch64.x<5>, !aarch64.x<1>\n",
        "aarch64.ldrsh_w_pre  [offset = -2] : ",
        "aarch64.str ,  [kind = x, offset = 8] : !aarch64.x<0>, !aarch64.x<1> -> ()\n",
        "aarch64.str ,  [kind = d, offset = 0] : ",
        "aarch64.strb ,  [offset = 3] : ",
        "aarch64.str_pre ,  [kind = w, offset = -4] : !aarch64.w<2>, !aarch64.x<1> -> !aarch64.x<1>\n",
        "aarch64.strh_post ,  [offset = 2] : ",
        "aarch64.ldp_x  [offset = 16] : !aarch64.x<31> -> !aarch64.x<8>, !aarch64.x<9>\n",
        "aarch64.ldp_w_post  [offset = 8] : ",
        "aarch64.ldpsw  [offset = 4] : ",
        "aarch64.stp_x_pre , ,  [offset = -16] : ",
        "aarch64.stp_w , ,  [offset = 0] : ",
        "aarch64.stnp_x , ,  [offset = 32] : ",
        "aarch64.ldr_reg ,  [option = 3] shift : ",
        "aarch64.ldrb_reg ,  [option = 2] : ",
        "aarch64.str_reg , ,  [kind = x, option = 3] : ",
        "aarch64.strh_reg , ,  [option = 6] shift : ",
        "aarch64.prfm  [prfop = 0, offset = 8] : !aarch64.x<1> -> ()\n",
        "aarch64.prfm  [prfop = 0, offset = 8] unscaled : ",
        "aarch64.prfm_reg ,  [prfop = 19, option = 3] shift : ",
        "aarch64.ldr_lit @foo+8 : -> !aarch64.x<14>\n",
        "aarch64.ldrsw_lit +12 : -> !aarch64.x<15>\n",
        "aarch64.prfm_lit -4 [prfop = 0] : -> ()\n",
    ] {
        assert!(text.contains(want), "没有 {want}{text}");
    }
    let verify = |ir: &str| {
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
        let s = StaticSingleAssignment::new(&mut cfg);
        ds.verify((&crate::test_exec(), &ctx), &s, s.block(s.cfg().top()).first_op().unwrap()).is_ok()
    };
    assert!(verify(&ir));
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap();
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    // 重定位里带的 op 编号读回后不同，不比
    let mc = |s: &StaticSingleAssignment<'_>, r| {
        let (bytes, fixups) = ds.print_mc(&ctx, s, r, 0, 0).unwrap().into_parts();
        (bytes, fixups.into_iter().map(|f| (f.at, f.kind, f.target, f.addend)).collect::<Vec<_>>())
    };
    assert_eq!(mc(&back, func_body(&back)), mc(&ssa, r));

    for (good, bad) in [
        ("[offset = 8] : !aarch64.x<1> -> !aarch64.x<0>", "[offset = 32768] : !aarch64.x<1> -> !aarch64.x<0>"),
        ("[offset = 8] : !aarch64.x<1> -> !aarch64.x<0>", "[offset = -257] : !aarch64.x<1> -> !aarch64.x<0>"),
        ("[offset = @foo+4]", "[offset = @foo+4] unscaled"),
        ("!aarch64.w<4>", "!aarch64.x<4>"),
        ("[offset = -2]", "[offset = 256]"),
        ("[offset = -16]", "[offset = -12]"),
        ("[offset = 32]", "[offset = 512]"),
        ("[option = 2]", "[option = 4]"),
        ("[prfop = 19,", "[prfop = 32,"),
        ("+12 : ->", "+13 : ->"),
        ("-4 [prfop = 0]", "-4 [prfop = 32]"),
    ] {
        assert!(ir.contains(good), "{good}\n{ir}");
        // 偏移的范围在字段类型上，读入时就拒收；其余由 verify 拒收
        let ir = ir.replace(good, bad);
        let accepted = ds.parse((&crate::test_exec(), &ctx), &ir).is_ok_and(|mut cfg| {
            let s = StaticSingleAssignment::new(&mut cfg);
            ds.verify((&crate::test_exec(), &ctx), &s, s.block(s.cfg().top()).first_op().unwrap()).is_ok()
        });
        assert!(!accepted, "改成 {bad} 应当报错");
    }
}

/// 浮点转换、系统寄存器、取地址的 IR 文字：打印成约定的写法，读回后打印、编码都不变；
/// 宽度组合、舍入方式、条件标志的有无不对由 verify 报错
#[test]
fn convert_ir_text() {
    let src = "adrp x0, foo\nadr x9, #12\nadd x2, x0, :tprel_hi12:bar, lsl #12\nadd x8, x2, :tprel_lo12_nc:bar\n\
               fcvt d1, s0\nfrintz d2, d1\nscvtf d3, x1\nucvtf s4, w1\nfmov d5, x1\nfmov s6, w1\nfcvtzs x3, d1\nfcvtnu w4, s0\nfmov x5, d1\nfmov d7, #1.0\n\
               cmp x0, #1\nmrs x6, NZCV\nmsr NZCV, x6\nmrs x7, TPIDR_EL0\nmsr TPIDR_EL0, x7\n";
    let mut ctx = Context::new();
    let ds = dialects();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, src).unwrap();
    });
    let ir = ds.print((&crate::test_exec(), &ctx), &ssa, false);
    // 值编号不入比对
    let text: String = ir.split('%').enumerate().map(|(i, t)| if i == 0 { t } else { t.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '#') }).collect();
    for want in [
        "aarch64.adrp @foo : -> !aarch64.x<0>\n",
        "aarch64.adr +12 : -> !aarch64.x<9>\n",
        "aarch64.add_tprel , @bar, hi : !aarch64.x<0> -> !aarch64.x<2>\n",
        "aarch64.add_tprel , @bar : !aarch64.x<2> -> !aarch64.x<8>\n",
        "aarch64.fcvt  [from = 32] : !aarch64.s<0> -> !aarch64.d<1>\n",
        "aarch64.frint  [round = z] : ",
        "aarch64.cvtf  signed wide : !aarch64.x<1> -> !aarch64.d<3>\n",
        "aarch64.cvtf  : ",
        "aarch64.fmov_to_fp  wide : ",
        "aarch64.fmov_to_fp  : ",
        "aarch64.fcvt_int  signed [round = z, from = 64] : ",
        "aarch64.fcvt_int  [round = n, from = 32] : ",
        "aarch64.fmov_to_gp  [from = 64] : ",
        "aarch64.fmov_imm [imm8 = 112] : -> !aarch64.d<7>\n",
        "aarch64.mrs  [sysreg = 55824] : !aarch64.nzcv -> !aarch64.x<6>\n",
        "aarch64.msr  [sysreg = 55824] : !aarch64.x<6> -> !aarch64.nzcv\n",
        "aarch64.mrs [sysreg = 56962] : -> !aarch64.x<7>\n",
        "aarch64.msr  [sysreg = 56962] : !aarch64.x<7>\n",
    ] {
        assert!(text.contains(want), "没有 {want}{text}");
    }
    let verify = |ir: &str| {
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
        let s = StaticSingleAssignment::new(&mut cfg);
        ds.verify((&crate::test_exec(), &ctx), &s, s.block(s.cfg().top()).first_op().unwrap()).is_ok()
    };
    assert!(verify(&ir));
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), &ir).unwrap();
    let back = StaticSingleAssignment::new(&mut cfg);
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &back, false), ir);
    // 重定位里带的 op 编号读回后不同，不比
    let mc = |s: &StaticSingleAssignment<'_>, r| {
        let (bytes, fixups) = ds.print_mc(&ctx, s, r, 0, 0).unwrap().into_parts();
        (bytes, fixups.into_iter().map(|f| (f.at, f.kind, f.target, f.addend)).collect::<Vec<_>>())
    };
    assert_eq!(mc(&back, func_body(&back)), mc(&ssa, r));

    for (good, bad) in [
        ("+12 : -> !aarch64.x<9>", "+12 : -> !aarch64.w<9>"),
        ("+12 : ->", "+1048576 : ->"),
        ("@bar : !aarch64.x<2> -> !aarch64.x<8>", "@bar : !aarch64.x<2> -> !aarch64.w<8>"),
        ("[from = 32] : !aarch64.s<0> -> !aarch64.d<1>", "[from = 64] : !aarch64.s<0> -> !aarch64.d<1>"),
        ("[round = z, from = 64]", "[round = x, from = 64]"),
        (" wide : !aarch64.x<1> -> !aarch64.d<5>", " : !aarch64.x<1> -> !aarch64.d<5>"),
        ("[from = 64] : !aarch64.d<1> -> !aarch64.x<5>", "[from = 32] : !aarch64.d<1> -> !aarch64.x<5>"),
        ("[sysreg = 55824] : !aarch64.nzcv", "[sysreg = 56962] : !aarch64.nzcv"),
        ("[sysreg = 56962] : !aarch64.x<7>", "[sysreg = 55824] : !aarch64.x<7>"),
    ] {
        assert!(ir.contains(good), "{good}\n{ir}");
        assert!(!verify(&ir.replace(good, bad)), "改成 {bad} 应当报错");
    }
}

/// 分批并行校验：都好时通过，几处坏的报次序上的第一个
#[test]
fn verify_reports_first() {
    let ds = dialects();
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let mut cfg = ControlFlowGraph::new(&ctx);
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let r = in_func(&mut ssa, |s, r| {
        ds.parse_asm("aarch64", &ctx, s, r, &"add x0, x0, #1\n".repeat(5000)).unwrap();
    });
    let ops: Vec<_> = ssa.block(ssa.region(r).blocks()[0]).ops().collect();
    let root = ssa.block(ssa.cfg().top()).first_op().unwrap();
    assert!(ds.verify((&crate::test_exec(), &ctx), &ssa, root).is_ok());
    for k in [4999, 3210, 700] {
        let mut op = ssa.op(ops[k]).get::<AddImm>().unwrap();
        op.imm = Lo12::Imm(4096);
        let new = ssa.op_mut(ops[k]).rewrite(&op, None).unwrap();
        assert_eq!(ds.verify((&crate::test_exec(), &ctx), &ssa, root).unwrap_err().0, new);
    }
}
