//! `FloatConstantPool`（`llvm-float-const-pool`）：选指令前把目标不能便宜生成的浮点常量放进常量池（同 LLVM 的
//! `ConstantPool`：aarch64 `adrp` + `ldr`，x86 `movsd [rip + ..]`）。不然每个 `f64` 常量要 `mov` + 3 个 `movk` + `fmov`。
//!
//! - 哪些常量便宜由目标定（[`PoolTarget`]）：aarch64 是 0 与 `fmov #imm` 编得下的（8 位：符号、3 位指数、4 位尾数），
//!   x86 只有 0（`xorps`）；其余 `f32` / `f64` 的 `llvm.mlir.constant` 进池；
//! - 每个函数一个池：`private constant` 的 `!llvm.array<N x i64>`，每项 8 字节放位型（`f32` 在低 4 字节，小端），
//!   同一位型共用一项；
//! - 常量换成 `addressof @池` + 常量下标的 `getelementptr` + `load`：同一块里共用一个 `addressof`（选指令后是一对
//!   `adrp` + `add`，`getelementptr` 的偏移折进 `ldr` 的立即数）。
//!
//! 要在模块里加全局量，在模块层跑：放在中端开头的模块层 pass 一组里（`llvm-const-copy-elim` 之后），不把后面按函数成组的
//! 中端 + 选指令切开。中端没有把常量全局量的读折回常量的规则，池里的读一直留到选指令。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, BlockId, TypeData, FloatKind, OpId, Sym, Ty, ValueId};
use mlirformat::dialects::{builtin, llvm};
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::conversions::Build;
use crate::behaviors::FpWidth;
use crate::{Pass, PassCx, PassError};

/// 选指令的目标：决定哪些浮点常量便宜
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolTarget {
    Aarch64,
    X86,
}

impl PoolTarget {
    /// 宽 `fw`、位型 `bits` 的常量不用进池
    fn cheap(self, bits: u64, fw: FpWidth) -> bool {
        if bits == 0 {
            return true;
        }
        match self {
            PoolTarget::X86 => false,
            // VFPExpandImm：指数 = NOT(b6):b6 重复:b5:b4，尾数 = b3..b0 后面补 0
            PoolTarget::Aarch64 if fw == FpWidth::F64 => bits & 0xffff_ffff_ffff == 0 && matches!((bits >> 54) & 0x1ff, 0x100 | 0x0ff),
            PoolTarget::Aarch64 => bits & 0x7_ffff == 0 && matches!((bits >> 25) & 0x3f, 0x20 | 0x1f),
        }
    }
}

/// 浮点常量放进常量池
pub struct FloatConstantPool {
    target: PoolTarget,
}

impl FloatConstantPool {
    pub fn new(target: PoolTarget) -> Self {
        Self { target }
    }
}

/// 常量只当 Rust `as`（浮点转整数）夹紧链的界限用：每个使用都是 `fcmp oge x, c` / `fcmp olt x, c`，且 `x` 直接被
/// `fptosi` / `fptoui` 转换。
/// aarch64 选指令把整条链折成一条饱和的 `fcvtz*`（`saturating_cast`），界限要是常量才认得出，不进池
fn cast_bound(ssa: &StaticSingleAssignment<'_>, c: ValueId) -> bool {
    let users = ssa.value(c).uses();
    !users.is_empty()
        && users.iter().all(|u| {
            ssa.op(u.op).get::<llvm::FCmpOp>().is_some_and(|f| {
                matches!(f.predicate, llvm::FCmpPredicate::Oge | llvm::FCmpPredicate::Olt)
                    && f.rhs == c
                    && ssa.value(f.lhs).uses().iter().any(|x| ssa.op(x.op).is::<llvm::FPToSIOp>() || ssa.op(x.op).is::<llvm::FPToUIOp>())
            })
        })
}

/// 常量 op 的（位型, 宽度）；不是 `f32` / `f64` 常量为 `None`
fn float_const(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(u64, FpWidth)> {
    let c = ssa.op(op).get::<llvm::ConstantOp>()?;
    let fw = FpWidth::of(ssa.cfg().interners().legacy_type(c.res))?;
    let bits = fw.const_bits(&c.value)?.cast_unsigned();
    Some((if fw == FpWidth::F64 { bits } else { bits & 0xffff_ffff }, fw))
}

impl Pass for FloatConstantPool {
    fn name(&self) -> &str {
        "llvm-float-const-pool"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        if !ssa.op(op).is::<builtin::ModuleOp>() {
            return Ok(());
        }
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<llvm::LLVMFuncOp>()).collect();
        let mut taken: Vec<String> = ssa.op(op).preorder().filter_map(|o| ssa.op(o).get::<llvm::GlobalOp>().map(|g| g.sym_name)).collect();
        let ptr = mlirformat::Cursor::fixed_type("!llvm.ptr");
        for f in funcs {
            let fname = match ssa.op(f).get::<llvm::LLVMFuncOp>().map(|x| x.sym_name) {
                Some(AttrData::Str { lit, .. }) => String::from(&*lit),
                _ => continue,
            };
            // 要进池的常量：（op, 位型, 宽度）
            let consts: Vec<(OpId, u64, FpWidth)> = ssa
                .op(f)
                .preorder()
                .filter_map(|o| float_const(ssa, o).filter(|&(b, d)| !self.target.cheap(b, d)).map(|(b, d)| (o, b, d)))
                .filter(|&(o, _, _)| ssa.value(ssa.op(o).result(0)).has_uses())
                .filter(|&(o, _, _)| !(self.target == PoolTarget::Aarch64 && cast_bound(ssa, ssa.op(o).result(0))))
                .collect();
            if consts.is_empty() {
                continue;
            }
            let mut slots: Vec<u64> = Vec::new();
            for &(_, b, _) in &consts {
                if !slots.contains(&b) {
                    slots.push(b);
                }
            }
            let mut name = format!("__fp_pool.{fname}");
            let mut k = 0;
            while taken.contains(&name) {
                k += 1;
                name = format!("__fp_pool.{fname}.{k}");
            }
            taken.push(name.clone());
            let n = slots.len();
            let body: Vec<String> = slots.iter().map(|b| format!("{}", b.cast_signed())).collect();
            let mut b = Build::new(ssa, cx.dialects());
            b.op(
                &llvm::GlobalOp {
                    global_type: mlirformat::Cursor::fixed_type(&format!("!llvm.array<{n} x i64>")),
                    constant: true,
                    sym_name: name.clone(),
                    linkage: AttrData::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from("<private>")), params: Vec::new() }), ty: None },
                    value: Some(AttrData::Builtin { name: Str::from("dense"), body: Str::from(format!("<[{}]>", body.join(", "))), ty: Some(mlirformat::Cursor::fixed_type(&format!("tensor<{n}xi64>"))) }),
                    alignment: Some(Attribute::of_int(8, Ty::I64)),
                    ..Default::default()
                },
                At::Before(f),
            );
            // 每块一个 addressof（放在块里第一个要进池的常量处）
            let mut bases: Vec<(BlockId, ValueId)> = Vec::new();
            for (c, bits, fw) in consts {
                let Some(blk) = b.ssa.op(c).parent_block() else { continue };
                let at = At::Before(c);
                let base = match bases.iter().find(|(x, _)| *x == blk) {
                    Some(&(_, v)) => v,
                    None => {
                        let h_res = b.ssa.cfg().interners().legacy_ty(&ptr);
                        let v = b.value(&llvm::AddressOfOp { global_name: AttrData::SymbolRef(alloc::vec![Str::from(name.clone())]), res: h_res, ..Default::default() }, at);
                        bases.push((blk, v));
                        v
                    }
                };
                let i = slots.iter().position(|&s| s == bits).expect("上面放进去了");
                let h_res = b.ssa.cfg().interners().legacy_ty(&ptr);
                let p = b.value(
                    &llvm::GEPOp {
                        base,
                        raw_constant_indices: Attribute::dense_array(32, &[i]),
                        elem_type: AttrData::Type(Ty::I64),
                        res: h_res,
                        ..Default::default()
                    },
                    at,
                );
                let ty = TypeData::Float(match fw {
                    FpWidth::F64 => FloatKind::F64,
                    FpWidth::F32 => FloatKind::F32,
                });
                let h_res = b.ssa.cfg().interners().legacy_ty(&ty);
                let v = b.value(&llvm::LoadOp { addr: p, res: h_res, ..Default::default() }, at);
                b.ssa.op_mut(c).replace(&[v]);
            }
        }
        Ok(())
    }
}
