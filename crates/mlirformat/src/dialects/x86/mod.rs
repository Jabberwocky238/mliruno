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

mod adc_mi;
mod amx_tile_load;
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
mod adc_mr;
mod adc_ri;
mod adc_rm;
mod adc_rr;
mod add_mi;
mod add_mr;
mod add_ri;
mod add_rm;
mod add_rr;
mod alu;
mod and_mi;
mod and_mr;
mod and_ri;
mod and_rm;
mod and_rr;
mod call;
mod cmp_mi;
mod cmp_mr;
mod cmp_ri;
mod cmp_rm;
mod cmp_rr;
mod common;
mod ctrl;
mod enc;
mod fallthrough;
mod cfi;
mod invoke;
mod landing_pad;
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
mod lea;
mod mem;
mod mov;
mod mov_mi;
mod mov_mr;
mod mov_ri;
mod mov_rm;
mod mov_rr;
mod nop;
mod or_mi;
mod or_mr;
mod or_ri;
mod or_rm;
mod or_rr;
mod pop;
mod prefix;
mod push;
mod reg;
mod sdm;
mod sdm_parse;
mod simd;
mod sbb_mi;
mod sbb_mr;
mod sbb_ri;
mod sbb_rm;
mod sbb_rr;
mod stack;
mod sub_mi;
mod sub_mr;
mod sub_ri;
mod sub_rm;
mod sub_rr;
mod symbol;
mod syscall;
mod test_mi;
mod test_mr;
mod test_ri;
mod test_rr;
mod ud2;
mod vex;
mod vinsn;
mod vreg;
mod xbegin;
mod xor_mi;
mod xor_mr;
mod xor_ri;
mod xor_rm;
mod xor_rr;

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

pub use adc_mi::AdcMi;
pub use amx_tile_load::TileLoadOp;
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
pub use adc_mr::AdcMr;
pub use adc_ri::AdcRi;
pub use adc_rm::AdcRm;
pub use adc_rr::AdcRr;
pub use add_mi::AddMi;
pub use add_mr::AddMr;
pub use add_ri::AddRi;
pub use add_rm::AddRm;
pub use add_rr::AddRr;
pub use and_mi::AndMi;
pub use and_mr::AndMr;
pub use and_ri::AndRi;
pub use and_rm::AndRm;
pub use and_rr::AndRr;
pub use call::Call;
pub use cmp_mi::CmpMi;
pub use cmp_mr::CmpMr;
pub use cmp_ri::CmpRi;
pub use cmp_rm::CmpRm;
pub use cmp_rr::CmpRr;
pub use fallthrough::Fallthrough;
pub use cfi::Cfi;
pub use invoke::Invoke;
pub use landing_pad::LandingPad;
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
pub use lea::Lea;
pub use mem::{Addr, Disp, Mem};
pub use mov_mi::MovMi;
pub use mov_mr::MovMr;
pub use mov_ri::MovRi;
pub use mov_rm::MovRm;
pub use mov_rr::MovRr;
pub use nop::Nop;
pub use or_mi::OrMi;
pub use or_mr::OrMr;
pub use or_ri::OrRi;
pub use or_rm::OrRm;
pub use or_rr::OrRr;
pub use prefix::Prefix;
pub use pop::Pop;
pub use push::Push;
pub use reg::{Eflags, Gpr, Size, X87};
pub use sdm::{EncVariant, Rc};
pub use simd::*;
pub use sbb_mi::SbbMi;
pub use sbb_mr::SbbMr;
pub use sbb_ri::SbbRi;
pub use sbb_rm::SbbRm;
pub use sbb_rr::SbbRr;
pub use sub_mi::SubMi;
pub use sub_mr::SubMr;
pub use sub_ri::SubRi;
pub use sub_rm::SubRm;
pub use sub_rr::SubRr;
pub use symbol::{PcRel, Symbol};
pub use syscall::Syscall;
pub use test_mi::TestMi;
pub use test_mr::TestMr;
pub use test_ri::TestRi;
pub use test_rr::TestRr;
pub use ud2::Ud2;
pub use xbegin::Xbegin;
pub use xor_mi::XorMi;
pub use xor_mr::XorMr;
pub use xor_ri::XorRi;
pub use xor_rm::XorRm;
pub use xor_rr::XorRr;

/// x86 方言：注册了本方言全部 op 的注册表。
///
/// 类型参数是机器模式：`X86`（缺省 [`Bits64`]）、`X86<Bits32>`（i386）、`X86<Bits16>`（`-code16`）。
#[derive(Debug)]
pub struct X86<M: X86Mode = Bits64> {
    ops: OpTable,
    mode: PhantomData<M>,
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

impl<M: X86Mode> Default for X86<M> {
    fn default() -> Self {
        let mut d = Self { ops: OpTable::new(), mode: PhantomData };
        d.register_vector();
        simd::register(&mut d);
        M::mode_ops(&mut d);
        d.register_op::<AddRr>();
        d.register_asm::<AddRr>();
        d.register_sdm::<AddRr>();
        d.register_op::<AddRi>();
        d.register_asm::<AddRi>();
        d.register_sdm::<AddRi>();
        d.register_op::<AddRm>();
        d.register_asm::<AddRm>();
        d.register_sdm::<AddRm>();
        d.register_op::<AddMr>();
        d.register_asm::<AddMr>();
        d.register_sdm::<AddMr>();
        d.register_op::<AddMi>();
        d.register_asm::<AddMi>();
        d.register_sdm::<AddMi>();
        d.register_op::<OrRr>();
        d.register_asm::<OrRr>();
        d.register_sdm::<OrRr>();
        d.register_op::<OrRi>();
        d.register_asm::<OrRi>();
        d.register_sdm::<OrRi>();
        d.register_op::<OrRm>();
        d.register_asm::<OrRm>();
        d.register_sdm::<OrRm>();
        d.register_op::<OrMr>();
        d.register_asm::<OrMr>();
        d.register_sdm::<OrMr>();
        d.register_op::<OrMi>();
        d.register_asm::<OrMi>();
        d.register_sdm::<OrMi>();
        d.register_op::<AdcRr>();
        d.register_asm::<AdcRr>();
        d.register_sdm::<AdcRr>();
        d.register_op::<AdcRi>();
        d.register_asm::<AdcRi>();
        d.register_sdm::<AdcRi>();
        d.register_op::<AdcRm>();
        d.register_asm::<AdcRm>();
        d.register_sdm::<AdcRm>();
        d.register_op::<AdcMr>();
        d.register_asm::<AdcMr>();
        d.register_sdm::<AdcMr>();
        d.register_op::<AdcMi>();
        d.register_asm::<AdcMi>();
        d.register_sdm::<AdcMi>();
        d.register_op::<SbbRr>();
        d.register_asm::<SbbRr>();
        d.register_sdm::<SbbRr>();
        d.register_op::<SbbRi>();
        d.register_asm::<SbbRi>();
        d.register_sdm::<SbbRi>();
        d.register_op::<SbbRm>();
        d.register_asm::<SbbRm>();
        d.register_sdm::<SbbRm>();
        d.register_op::<SbbMr>();
        d.register_asm::<SbbMr>();
        d.register_sdm::<SbbMr>();
        d.register_op::<SbbMi>();
        d.register_asm::<SbbMi>();
        d.register_sdm::<SbbMi>();
        d.register_op::<AndRr>();
        d.register_asm::<AndRr>();
        d.register_sdm::<AndRr>();
        d.register_op::<AndRi>();
        d.register_asm::<AndRi>();
        d.register_sdm::<AndRi>();
        d.register_op::<AndRm>();
        d.register_asm::<AndRm>();
        d.register_sdm::<AndRm>();
        d.register_op::<AndMr>();
        d.register_asm::<AndMr>();
        d.register_sdm::<AndMr>();
        d.register_op::<AndMi>();
        d.register_asm::<AndMi>();
        d.register_sdm::<AndMi>();
        d.register_op::<SubRr>();
        d.register_asm::<SubRr>();
        d.register_sdm::<SubRr>();
        d.register_op::<SubRi>();
        d.register_asm::<SubRi>();
        d.register_sdm::<SubRi>();
        d.register_op::<SubRm>();
        d.register_asm::<SubRm>();
        d.register_sdm::<SubRm>();
        d.register_op::<SubMr>();
        d.register_asm::<SubMr>();
        d.register_sdm::<SubMr>();
        d.register_op::<SubMi>();
        d.register_asm::<SubMi>();
        d.register_sdm::<SubMi>();
        d.register_op::<XorRr>();
        d.register_asm::<XorRr>();
        d.register_sdm::<XorRr>();
        d.register_op::<XorRi>();
        d.register_asm::<XorRi>();
        d.register_sdm::<XorRi>();
        d.register_op::<XorRm>();
        d.register_asm::<XorRm>();
        d.register_sdm::<XorRm>();
        d.register_op::<XorMr>();
        d.register_asm::<XorMr>();
        d.register_sdm::<XorMr>();
        d.register_op::<XorMi>();
        d.register_asm::<XorMi>();
        d.register_sdm::<XorMi>();
        d.register_op::<CmpRr>();
        d.register_asm::<CmpRr>();
        d.register_sdm::<CmpRr>();
        d.register_op::<CmpRi>();
        d.register_asm::<CmpRi>();
        d.register_sdm::<CmpRi>();
        d.register_op::<CmpRm>();
        d.register_asm::<CmpRm>();
        d.register_sdm::<CmpRm>();
        d.register_op::<CmpMr>();
        d.register_asm::<CmpMr>();
        d.register_sdm::<CmpMr>();
        d.register_op::<CmpMi>();
        d.register_asm::<CmpMi>();
        d.register_sdm::<CmpMi>();
        d.register_op::<TestRr>();
        d.register_asm::<TestRr>();
        d.register_sdm::<TestRr>();
        d.register_op::<TestRi>();
        d.register_asm::<TestRi>();
        d.register_sdm::<TestRi>();
        d.register_op::<TestMr>();
        d.register_asm::<TestMr>();
        d.register_sdm::<TestMr>();
        d.register_op::<TestMi>();
        d.register_asm::<TestMi>();
        d.register_sdm::<TestMi>();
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
        d.register_op::<Lea>();
        d.register_asm::<Lea>();
        d.register_sdm::<Lea>();
        d.register_op::<Fallthrough>();
        d.register_op::<Cfi>();
        d.register_asm::<Cfi>();
        d.register_mc::<Cfi>();
        d.register_op::<Invoke>();
        d.register_asm::<Invoke>();
        d.register_mc::<Invoke>();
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
