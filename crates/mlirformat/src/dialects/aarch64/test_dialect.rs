//! aarch64 方言整体（mod.rs） 的单元测试。

use mlircontext::{Context, Op};

use super::*;
use crate::{At, Dialects, SsaCfg, parse_asm, parse_mc, print, print_asm, print_mc};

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
    // 别名共用助记符：`mov` 的候选里有 add_imm、movz、movn、orr_imm、orr_shift，按登记顺序逐个试
    let movs = ds.by_mnemonic("aarch64", "mov");
    for n in ["aarch64.add_imm", "aarch64.movz", "aarch64.movn", "aarch64.orr_imm", "aarch64.orr_shift"] {
        assert!(movs.contains(&ds.kind_of(n).unwrap()), "{n}");
    }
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
    let add = ssa.create(
        "aarch64.add_imm",
        AddImm {
            rn: x1,
            rd: Gpr { wide: true, num: None },
            imm12: 16,
            ..AddImm::default()
        }
        .state(),
    );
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

/// 每个 op 各一条：汇编 → 包进 `func.func`（读到的未定义寄存器成为函数参数）→ IR 文字 → 读回 → 机器码、IR 都不变
#[test]
fn ir_round_trip() {
    use mlircontext::{FunctionType, Type};

    use crate::dialects::func::{FuncDialect, FuncOp};
    use crate::parse;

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
    let ctx = Context::new();
    let mut ds = dialects();
    let mut f = FuncDialect::default();
    f.register_op::<FuncOp>();
    ds.add(f);

    // 先在草稿里读一遍，得到 live-in 的类型作为函数签名；再建 func.func，把同一段汇编读进它的入口块（live-in 依次成为参数）
    let mut draft = SsaCfg::new();
    let dtop = draft.top();
    parse_asm(&ds, "aarch64", &ctx, &mut draft, dtop, src).unwrap();
    let inputs = draft.args(dtop).iter().map(|&v| draft.value_type(v).clone()).collect();
    let mut ssa = SsaCfg::new();
    let func = FuncOp {
        sym_name: "f".into(),
        function_type: Type::Function(alloc::boxed::Box::new(FunctionType {
            inputs,
            results: alloc::vec::Vec::new(),
        })),
        ..FuncOp::default()
    };
    let top = ssa.top();
    let op = ssa.create("func.func", func.state());
    ssa.insert(op, At::End(top));
    let entry = ssa.add_block(ssa.region(op, 0));
    parse_asm(&ds, "aarch64", &ctx, &mut ssa, entry, src).unwrap();
    let mc = print_mc(&ds, &ctx, &ssa, entry).unwrap();
    assert_eq!(mc, print_mc(&ds, &ctx, &draft, dtop).unwrap());
    let ir = print(&ds, &ctx, &ssa, false);
    assert!(!ir.contains("UNKNOWN"), "{ir}");

    let back = parse(&ds, &ctx, &ir).unwrap_or_else(|e| panic!("{e}\n{ir}"));
    assert_eq!(print(&ds, &ctx, &back, false), ir);
    let fop = back.first_op(back.top()).unwrap();
    let bentry = back.blocks(back.region(fop, 0))[0];
    assert_eq!(print_mc(&ds, &ctx, &back, bentry).unwrap(), mc);
    assert_eq!(print_asm(&ds, &ctx, &back, bentry).unwrap(), print_asm(&ds, &ctx, &ssa, entry).unwrap());
}
