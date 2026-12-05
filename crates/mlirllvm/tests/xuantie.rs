//! Instructions from outside, by the example of T-Head XuanTie's RISC-V extensions (XTheadBa,
//! XTheadBb, XTheadCondMov): a plugin registers an intrinsic for each, kept for the target as
//! an instruction of its own ([`LegalOp::Ext`]), and encodes it ([`Insts`]). The words are
//! checked as written here, and against llvm-mc's disassembler when there is one (`LLVM_MC`).

use std::io::Write;
use std::process::{Command, Stdio};

use mlirllvm::{Error, Expand, Insts, Intrinsic, LegalOp, Lowering, Operand, OptLevel, Plugin, Prop, Registry, Sig, Target, Type, Words};

/// A XuanTie intrinsic: `llvm.xuantie.<inst>` of `params` `i32`s to an `i32`, kept for the
/// target as the instruction `th.<inst>`.
struct Th {
    name: &'static str,
    inst: &'static str,
    params: usize,
}

impl Intrinsic for Th {
    fn name(&self) -> &str {
        self.name
    }
    fn ret(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::Int(32))]
    }
    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::Int(32)); self.params]
    }
    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem]
    }
    fn target(&self) -> &str {
        "riscv32"
    }
    fn machine(&self) -> Option<LegalOp> {
        Some(LegalOp::Ext(self.inst.into()))
    }
    fn lower(&self, _: &mut Expand<'_>) -> Result<Lowering, Error> {
        Ok(Lowering::Keep)
    }
}

/// The intrinsics: `addsl(a, b, n)` is `a + (b << n)` (`n` a constant 0..3); `ff1(a)` the
/// leading zeros; `rev(a)` the bytes reversed; `mveqz(a, c)` `c == 0 ? a : 0`.
struct XuanTie;

impl Plugin for XuanTie {
    fn register(&self, r: &mut Registry<'_>) {
        r.intrinsic(Box::new(Th { name: "llvm.xuantie.addsl", inst: "th.addsl", params: 3 }));
        r.intrinsic(Box::new(Th { name: "llvm.xuantie.ff1", inst: "th.ff1", params: 1 }));
        r.intrinsic(Box::new(Th { name: "llvm.xuantie.rev", inst: "th.rev", params: 1 }));
        r.intrinsic(Box::new(Th { name: "llvm.xuantie.mveqz", inst: "th.mveqz", params: 2 }));
    }
}

/// An instruction of the `custom-0` opcode, as the XThead extensions encode theirs:
/// `funct7 rs2 rs1 001 rd 0001011`.
fn custom0(funct7: u32, rs2: u8, rs1: u8, rd: u8) -> u32 {
    funct7 << 25 | u32::from(rs2) << 20 | u32::from(rs1) << 15 | 1 << 12 | u32::from(rd) << 7 | 0b000_1011
}

/// The encodings, as the XuanTie manuals give them.
struct XuanTieInsts;

impl Insts for XuanTieInsts {
    fn riscv32(&self, name: &str, ops: &[Operand], results: &[u8], out: &mut Words) -> Option<Result<(), Error>> {
        let rd = *results.first()?;
        let w = match (name, ops) {
            ("th.addsl", [Operand::Reg(a), Operand::Reg(b), Operand::Imm(n @ 0..=3)]) => custom0(*n as u32, *b, *a, rd),
            ("th.addsl", _) => return Some(Err(Error("th.addsl: a shift of a constant 0..3".into()))),
            ("th.ff1", [Operand::Reg(a)]) => custom0(0b100_0011, 0, *a, rd),
            ("th.rev", [Operand::Reg(a)]) => custom0(0b100_0001, 0, *a, rd),
            ("th.mveqz", [Operand::Reg(a), Operand::Reg(c)]) => {
                // rd = 0 (`addi rd, x0, 0`), then rd = a where c is 0
                out.push(u32::from(rd) << 7 | 0b001_0011);
                custom0(0b010_0000, *c, *a, rd)
            }
            _ => return None,
        };
        out.push(w);
        Some(Ok(()))
    }
}

const SRC: &str = "declare i32 @llvm.xuantie.addsl(i32, i32, i32)
declare i32 @llvm.xuantie.ff1(i32)
declare i32 @llvm.xuantie.rev(i32)
declare i32 @llvm.xuantie.mveqz(i32, i32)

define i32 @index(i32 %base, i32 %i) {
  %1 = call i32 @llvm.xuantie.addsl(i32 %base, i32 %i, i32 2)
  ret i32 %1
}

define i32 @bits(i32 %a, i32 %c) {
  %1 = call i32 @llvm.xuantie.ff1(i32 %a)
  %2 = call i32 @llvm.xuantie.rev(i32 %1)
  %3 = call i32 @llvm.xuantie.mveqz(i32 %2, i32 %c)
  ret i32 %3
}
";

/// The words of each function of `SRC` compiled at `level` with the plugin.
fn compiled(level: OptLevel) -> Vec<(String, Vec<u32>)> {
    let mut r = Registry::builtin();
    r.load(&XuanTie);
    let m = mlirllvm::parse(SRC).unwrap();
    let target = Target::parse("riscv32-unknown-linux-gnu").unwrap();
    let c = mlirllvm::compile_with(&m, &r, target, level, &moremath::ThreadSingle, &XuanTieInsts).unwrap_or_else(|e| panic!("{level:?}: {}", e.0));
    c.code.iter().map(|f| (f.name.clone(), f.bytes.chunks(4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])).collect())).collect()
}

#[test]
fn xuantie_instructions_are_encoded() {
    for level in [OptLevel::O0, OptLevel::O2] {
        let fs = compiled(level);
        let words = |name: &str| fs.iter().find(|(n, _)| n == name).map(|(_, w)| w.clone()).unwrap_or_default();
        // the result in t0 (x5), the operands read into t1 (x6) and t2 (x7)
        assert!(words("index").contains(&custom0(2, 7, 6, 5)), "{level:?}: no th.addsl t0, t1, t2, 2");
        let bits = words("bits");
        assert!(bits.contains(&custom0(0b100_0011, 0, 6, 5)), "{level:?}: no th.ff1 t0, t1");
        assert!(bits.contains(&custom0(0b100_0001, 0, 6, 5)), "{level:?}: no th.rev t0, t1");
        assert!(bits.contains(&custom0(0b010_0000, 7, 6, 5)), "{level:?}: no th.mveqz t0, t1, t2");
    }
}

#[test]
fn xuantie_instructions_disassemble() {
    let Ok(mc) = std::env::var("LLVM_MC") else {
        eprintln!("no LLVM_MC, skipped");
        return;
    };
    let mut input = String::new();
    for (_, words) in compiled(OptLevel::O2) {
        for w in words {
            let b = w.to_le_bytes();
            input.push_str(&format!("0x{:02x} 0x{:02x} 0x{:02x} 0x{:02x}\n", b[0], b[1], b[2], b[3]));
        }
    }
    let Ok(mut child) = Command::new(mc).args(["--disassemble", "--triple=riscv32", "-mattr=+xtheadba,+xtheadbb,+xtheadcondmov"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() else {
        eprintln!("no llvm-mc, skipped");
        return;
    };
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    for inst in ["th.addsl\tt0, t1, t2, 2", "th.ff1\tt0, t1", "th.rev\tt0, t1", "th.mveqz\tt0, t1, t2"] {
        assert!(text.contains(inst), "llvm-mc does not read {inst:?} back:\n{text}");
    }
    assert!(!text.contains("invalid"), "{text}");
}

#[test]
fn other_targets_refuse_them() {
    let mut r = Registry::builtin();
    r.load(&XuanTie);
    let m = mlirllvm::parse(SRC).unwrap();
    for triple in ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu", "mipsel-unknown-linux-gnu"] {
        let target = Target::parse(triple).unwrap();
        assert!(mlirllvm::compile_with(&m, &r, target, OptLevel::O0, &moremath::ThreadSingle, &XuanTieInsts).is_err(), "{triple}");
    }
}
