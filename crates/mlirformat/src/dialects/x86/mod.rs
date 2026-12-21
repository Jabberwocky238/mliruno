//! x86 方言（x86-64，SPEC 6.9 x86 预定）：一个 op 一个文件，一种语义 + 一种操作数形式一个 op。
//!
//! - 汇编语法：Intel（`add rax, qword ptr [rcx + 8]`），打印与 llvm-mc `-output-asm-variant=1` 一致。
//! - 寄存器放在值的类型上（[`Gpr`]：`!x86.r8` … `!x86.r64<n>`）；`al`/`ax`/`eax`/`rax` 同一单元，读的位宽由 op 决定，
//!   op 的位宽取自结果寄存器的类型（没有结果寄存器时用属性 `size`）。写 8 / 16 位只改低位：op 把旧值读入合并。
//! - 条件标志是值（[`Eflags`]）：算术 op 多一个 `!x86.eflags` 结果，`adc` / `sbb` / `jcc` 读它。
//! - 同一运算的不同操作数形式（寄存器 / 立即数 / 内存）operand 个数或种类不同，分开（`add_rr`、`add_ri`、`add_rm`、`add_mr`、`add_mi`）；
//!   只是编码不同（`83` 与 `81`、短形式、方向位、位移长度、多余的 SIB）合并，用属性记下，机器码逐字节读回。
//! - 远近跳转是不同 op（`jmp_rel8` / `jmp_rel32`，`jcc_rel8` / `jcc_rel32`）；fixup 名字按 mlirtarget 预定（[`X86Fixups`]）。
//! - 机器码读入：MATCH 按前缀组合（无 / 66 / REX / 66+REX）各列一条模式；读出后重新编码须逐字节一致，否则不认
//!   （多余前缀、`ah` 一类寄存器都在这里挡下）。
//! - 上游 MLIR x86 方言的向量 op（`x86.avx*`、`x86.amx.*`，`#[mlir::op]` 生成，只有 IR 形式）也在本方言，由 [`X86::register_vector`] 注册（缺省已注册）。
//! - 尚未做：`ah`/`ch`/`dh`/`bh`、移位、乘除、inc/dec/neg/not、movzx/movsx、setcc/cmovcc、SSE / AVX、立即数里的符号。

mod amx_tile_load;
mod asm_blob;
mod amx_tile_mulf;
mod amx_tile_muli;
mod amx_tile_store;
mod amx_tile_zero;
mod avx10_dot_i8;
mod avx512_cvt_f32_to_bf16;
mod avx512_dot;
mod avx512_mask_compress;
mod avx512_mask_rndscale;
mod avx512_mask_scalef;
mod avx512_vp2intersect;
mod avx_bcst_to_f32;
mod avx_cvt_even_to_f32;
mod avx_cvt_odd_to_f32;
mod avx_dot;
mod avx_dot_i8;
mod avx_rsqrt;
mod call;
mod common;
mod sysv64;
mod enc;
mod fallthrough;
mod cfi;
mod invoke;
mod landing_pad;
mod lea_tpoff;
mod fixups;
mod hlt;
mod imm;
mod int3;
mod jcc_rel32;
mod jcc_rel8;
mod jcxz;
mod jecxz;
mod jrcxz;
mod jmp_rel32;
mod jmp_rel8;
mod jump;
mod mem;
mod mov;
mod mov_mi;
mod mov_mr;
mod mov_ri;
mod mov_rm;
mod mov_rr;
mod nop;
mod pop;
mod prefix;
mod push;
mod reg;
mod sdm;
mod sdm_parse;
mod simd;
// 生成的机器 op 按类分的其余子模块与它们的注册（scripts/x86/gen_simd.py）
mod apx;
mod generated;
mod scalar;
mod system;
mod x87;
mod stack;
mod symbol;
mod syscall;
mod ud2;
mod vex;
mod vinsn;
mod vreg;
mod xbegin;

#[cfg(test)]
mod test_alu;
#[cfg(test)]
mod test_dialect;
#[cfg(test)]
mod test_util;

use core::marker::PhantomData;

use mlircontext::{Dim, Type};

use crate::{Dialect, OpTable};

/// 位数等于向量 `t` 首维长度的整数（`vector<16xf32>` → `i16`），上游 x86 方言掩码 / 立即数的类型
fn lane_bits(t: &Type<'_>) -> Type<'static> {
    let n = match t {
        Type::Shaped(s) => match s.shape.as_deref() {
            Some([Dim::Static(n), ..]) => *n as u32,
            _ => 0,
        },
        _ => 0,
    };
    Type::Integer { signedness: mlircontext::Signedness::Signless, width: n }
}

pub use amx_tile_load::TileLoadOp;
pub use asm_blob::AsmBlob;
pub use sdm::{Bits16, Bits32, Bits64, X86Mode};
pub use vinsn::OpWidth;
pub use amx_tile_mulf::TileMulFOp;
pub use amx_tile_muli::TileMulIOp;
pub use amx_tile_store::TileStoreOp;
pub use amx_tile_zero::TileZeroOp;
pub use avx10_dot_i8::AVX10DotInt8Op;
pub use avx512_cvt_f32_to_bf16::CvtPackedF32ToBF16Op;
pub use avx512_dot::DotBF16Op;
pub use avx512_mask_compress::MaskCompressOp;
pub use avx512_mask_rndscale::MaskRndScaleOp;
pub use avx512_mask_scalef::MaskScaleFOp;
pub use avx512_vp2intersect::Vp2IntersectOp;
pub use avx_bcst_to_f32::BcstToPackedF32Op;
pub use avx_cvt_even_to_f32::CvtPackedEvenIndexedToF32Op;
pub use avx_cvt_odd_to_f32::CvtPackedOddIndexedToF32Op;
pub use avx_dot::DotOp;
pub use avx_dot_i8::DotInt8Op;
pub use avx_rsqrt::RsqrtOp;
pub use imm::ImmOp;
pub use vreg::{Kreg, Mmx, Tmm, VecWidth, Vreg};
pub use call::Call;
pub use fallthrough::Fallthrough;
pub use cfi::Cfi;
pub use invoke::Invoke;
pub use landing_pad::LandingPad;
pub use lea_tpoff::LeaTpoff;
pub use fixups::X86Fixups;
pub use hlt::Hlt;
pub use int3::Int3;
pub use jcc_rel32::JccRel32;
pub use jcc_rel8::JccRel8;
pub use jcxz::Jcxz;
pub use jecxz::Jecxz;
pub use jrcxz::Jrcxz;
pub use jmp_rel32::JmpRel32;
pub use jmp_rel8::JmpRel8;
pub use mem::{Addr, Disp, Mem};
pub use mov_mi::MovMi;
pub use mov_mr::MovMr;
pub use mov_ri::MovRi;
pub use mov_rm::MovRm;
pub use mov_rr::MovRr;
pub use nop::Nop;
pub use prefix::Prefix;
pub use pop::Pop;
pub use push::Push;
pub use reg::{Eflags, Gpr, Size, X87};
pub use sysv64::SysV64;
pub use sdm::{EncVariant, Rc};
pub use apx::*;
pub use scalar::*;
pub use simd::*;
pub use system::*;
pub use x87::*;
pub use symbol::{PcRel, Symbol};
pub use syscall::Syscall;
pub use ud2::Ud2;
pub use xbegin::Xbegin;

/// x86 方言：注册了本方言全部 op 的注册表。
///
/// 类型参数是机器模式：`X86`（缺省 [`Bits64`]）、`X86<Bits32>`（i386）、`X86<Bits16>`（`-code16`）。
#[derive(Debug)]
pub struct X86<M: X86Mode = Bits64> {
    ops: OpTable,
    mode: PhantomData<M>,
    /// 登记机器码读写并解析编码串（[`X86::ir`] 不登记：只读写 IR 文字时不付解析五千多个编码串的钱）
    codec: bool,
}

impl<M: X86Mode> Dialect for X86<M> {
    const NAMESPACE: &str = "x86";

    fn ops(&self) -> &OpTable {
        &self.ops
    }

    fn ops_mut(&mut self) -> &mut OpTable {
        &mut self.ops
    }

    fn fixups(&self) -> Option<alloc::boxed::Box<dyn crate::Fixups>> {
        Some(alloc::boxed::Box::new(X86Fixups))
    }

    fn mode(&self) -> u32 {
        sdm::Mode::of(M::BITS).raw()
    }

    /// 段前缀、`67`（地址宽度）查表时跳过，由 op 自己读；`66` / `F2` / `F3` / `F0` 可与它们交错
    fn mc_prefixes(&self) -> crate::McPrefixes {
        crate::McPrefixes { skip: &[0x26, 0x2E, 0x36, 0x3E, 0x64, 0x65, 0x67], keep: &[0x66, 0xF2, 0xF3, 0xF0] }
    }
}

pub(crate) use sdm_parse::SdmTable;

impl<M: X86Mode> X86<M> {
    /// 给已注册的、SDM 形式编码的 op `T` 加上机器码读写，并解析它的编码串（[`sdm::SdmSource`]）：编码表存进本方言的
    /// 注册表，随 [`Dialects`](crate::Dialects) 走，读写时由分派设到游标 / 打印器上（[`sdm::SdmSource`] 只在这里解析一次）。
    ///
    /// # Panics
    ///
    /// `T` 尚未注册，或编码串写错时。
    fn register_sdm<T>(&mut self) -> &mut Self
    where
        T: for<'a> mlircontext::Op<'a> + for<'a> crate::MCParse<'a> + crate::MCPrint + sdm::SdmSource,
    {
        if !self.codec {
            return self;
        }
        self.register_mc::<T>();
        let t = T::SDM_SRC.parse().unwrap_or_else(|e| panic!("{e}"));
        self.ops.set_sdm(<T as mlircontext::Op<'_>>::NAME, t);
        self
    }

    /// 注册上游 MLIR x86 方言的向量 op（`x86.avx*`、`x86.amx.*`）
    pub fn register_vector(&mut self) -> &mut Self {
        self.register_op::<TileLoadOp>();
        self.register_asm::<TileLoadOp>();
        self.register_mc::<TileLoadOp>();
        self.register_op::<TileMulFOp>();
        self.register_asm::<TileMulFOp>();
        self.register_mc::<TileMulFOp>();
        self.register_op::<TileMulIOp>();
        self.register_asm::<TileMulIOp>();
        self.register_mc::<TileMulIOp>();
        self.register_op::<TileStoreOp>();
        self.register_asm::<TileStoreOp>();
        self.register_mc::<TileStoreOp>();
        self.register_op::<TileZeroOp>();
        self.register_asm::<TileZeroOp>();
        self.register_mc::<TileZeroOp>();
        self.register_op::<AVX10DotInt8Op>();
        self.register_asm::<AVX10DotInt8Op>();
        self.register_mc::<AVX10DotInt8Op>();
        self.register_op::<CvtPackedF32ToBF16Op>();
        self.register_asm::<CvtPackedF32ToBF16Op>();
        self.register_mc::<CvtPackedF32ToBF16Op>();
        self.register_op::<DotBF16Op>();
        self.register_asm::<DotBF16Op>();
        self.register_mc::<DotBF16Op>();
        self.register_op::<MaskCompressOp>();
        self.register_asm::<MaskCompressOp>();
        self.register_mc::<MaskCompressOp>();
        self.register_op::<MaskRndScaleOp>();
        self.register_asm::<MaskRndScaleOp>();
        self.register_mc::<MaskRndScaleOp>();
        self.register_op::<MaskScaleFOp>();
        self.register_asm::<MaskScaleFOp>();
        self.register_mc::<MaskScaleFOp>();
        self.register_op::<Vp2IntersectOp>();
        self.register_asm::<Vp2IntersectOp>();
        self.register_mc::<Vp2IntersectOp>();
        self.register_op::<BcstToPackedF32Op>();
        self.register_asm::<BcstToPackedF32Op>();
        self.register_mc::<BcstToPackedF32Op>();
        self.register_op::<CvtPackedEvenIndexedToF32Op>();
        self.register_asm::<CvtPackedEvenIndexedToF32Op>();
        self.register_mc::<CvtPackedEvenIndexedToF32Op>();
        self.register_op::<CvtPackedOddIndexedToF32Op>();
        self.register_asm::<CvtPackedOddIndexedToF32Op>();
        self.register_mc::<CvtPackedOddIndexedToF32Op>();
        self.register_op::<DotOp>();
        self.register_asm::<DotOp>();
        self.register_mc::<DotOp>();
        self.register_op::<DotInt8Op>();
        self.register_asm::<DotInt8Op>();
        self.register_mc::<DotInt8Op>();
        self.register_op::<ImmOp>();
        self.register_asm::<ImmOp>();
        self.register_mc::<ImmOp>();
        self.register_op::<RsqrtOp>();
        self.register_asm::<RsqrtOp>();
        self.register_mc::<RsqrtOp>();
        self
    }
}

/// 预实例化：常用机器模式（64 / 32 / 16 位）的方言构造（带编解码的 `default`、只读写 IR 的 `ir`）在本 crate 单态化
/// 一次。工作区开了 `-Zshare-generics`（`.cargo/config.toml`），下游的 `X86::<Bits64>::default()` 等直接链接这里的实例，
/// 不再各自展开 4000 多个 op 的登记代码、重做 ThinLTO。只取函数指针、从不调用；其他组合照旧在下游展开
// 不加 inline(never) 时这个小函数会被 rustc 自动当成可跨 crate 内联的，上游不生成它，预实例化就落空
#[doc(hidden)]
#[inline(never)]
pub fn prebuilt() -> (Prebuilt<Bits64>, Prebuilt<Bits32>, Prebuilt<Bits16>) {
    (prebuilt_of::<Bits64>(), prebuilt_of::<Bits32>(), prebuilt_of::<Bits16>())
}

/// 一种模式的预实例化：带编解码的构造、只读写 IR 的构造、加进 [`Dialects`](crate::Dialects)
#[doc(hidden)]
pub type Prebuilt<M> = (fn() -> X86<M>, fn() -> X86<M>, fn(&mut crate::Dialects, X86<M>));

fn prebuilt_of<M: X86Mode>() -> Prebuilt<M> {
    (X86::<M>::default, X86::<M>::ir, crate::Dialects::add::<X86<M>>)
}

impl<M: X86Mode> Default for X86<M> {
    /// 全部 op，带汇编与机器码读写（解析各 op 的编码串）
    fn default() -> Self {
        Self::with_codec(true)
    }
}

impl<M: X86Mode> X86<M> {
    /// 全部 op，只为读写 IR 文字：SDM 形式的 op 不登记机器码读写、不解析编码串（注册快一个数量级）；它们的汇编
    /// 打印也用不了。要出汇编 / 机器码用 [`Default::default`]
    pub fn ir() -> Self {
        Self::with_codec(false)
    }

    fn with_codec(codec: bool) -> Self {
        let mut d = Self { ops: OpTable::new(), mode: PhantomData, codec };
        d.register_vector();
        generated::register(&mut d);
        M::mode_ops(&mut d);
        d.register_op::<MovRr>();
        d.register_asm::<MovRr>();
        d.register_sdm::<MovRr>();
        d.register_op::<MovRi>();
        d.register_asm::<MovRi>();
        d.register_sdm::<MovRi>();
        d.register_op::<MovRm>();
        d.register_asm::<MovRm>();
        d.register_sdm::<MovRm>();
        d.register_op::<MovMr>();
        d.register_asm::<MovMr>();
        d.register_sdm::<MovMr>();
        d.register_op::<MovMi>();
        d.register_asm::<MovMi>();
        d.register_sdm::<MovMi>();
        d.register_op::<AsmBlob>();
        d.register_asm::<AsmBlob>();
        d.register_mc::<AsmBlob>();
        d.register_op::<Fallthrough>();
        d.register_op::<Cfi>();
        d.register_asm::<Cfi>();
        d.register_mc::<Cfi>();
        d.register_op::<Invoke>();
        d.register_asm::<Invoke>();
        d.register_mc::<Invoke>();
        d.register_op::<LeaTpoff>();
        d.register_asm::<LeaTpoff>();
        d.register_mc::<LeaTpoff>();
        d.register_op::<LandingPad>();
        d.register_asm::<LandingPad>();
        d.register_mc::<LandingPad>();
        d.register_asm::<Fallthrough>();
        d.register_mc::<Fallthrough>();
        d.register_op::<JmpRel8>();
        d.register_asm::<JmpRel8>();
        d.register_sdm::<JmpRel8>();
        d.register_op::<JccRel8>();
        d.register_asm::<JccRel8>();
        d.register_sdm::<JccRel8>();
        d.register_op::<Jcxz>();
        d.register_asm::<Jcxz>();
        d.register_sdm::<Jcxz>();
        d.register_op::<Jecxz>();
        d.register_asm::<Jecxz>();
        d.register_sdm::<Jecxz>();
        d.register_op::<Jrcxz>();
        d.register_asm::<Jrcxz>();
        d.register_sdm::<Jrcxz>();
        d.register_op::<Xbegin>();
        d.register_asm::<Xbegin>();
        d.register_sdm::<Xbegin>();
        d.register_op::<Prefix>();
        d.register_asm::<Prefix>();
        d.register_mc::<Prefix>();
        d.register_op::<JmpRel32>();
        d.register_asm::<JmpRel32>();
        d.register_sdm::<JmpRel32>();
        d.register_op::<JccRel32>();
        d.register_asm::<JccRel32>();
        d.register_sdm::<JccRel32>();
        d.register_op::<Call>();
        d.register_asm::<Call>();
        d.register_sdm::<Call>();
        d.register_op::<Push>();
        d.register_asm::<Push>();
        d.register_sdm::<Push>();
        d.register_op::<Pop>();
        d.register_asm::<Pop>();
        d.register_sdm::<Pop>();
        d.register_op::<Nop>();
        d.register_asm::<Nop>();
        d.register_sdm::<Nop>();
        d.register_op::<Int3>();
        d.register_asm::<Int3>();
        d.register_sdm::<Int3>();
        d.register_op::<Ud2>();
        d.register_asm::<Ud2>();
        d.register_sdm::<Ud2>();
        d.register_op::<Hlt>();
        d.register_asm::<Hlt>();
        d.register_sdm::<Hlt>();
        d.register_op::<Syscall>();
        d.register_asm::<Syscall>();
        d.register_sdm::<Syscall>();
        d
    }
}
