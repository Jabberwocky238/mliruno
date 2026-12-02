//! LLVM's bitstream container (`llvm/Bitstream`): fixed and VBR fields, blocks with their
//! abbreviation width and length word, unabbreviated and abbreviated records, `BLOCKINFO`.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::Error;

fn err<T>(msg: impl Into<String>) -> Result<T, Error> {
    Err(Error(format!("llvm bitcode: {}", msg.into())))
}

const END_BLOCK: u64 = 0;
const ENTER_SUBBLOCK: u64 = 1;
const DEFINE_ABBREV: u64 = 2;
const UNABBREV_RECORD: u64 = 3;

/// Writes a bitstream: unabbreviated records, and blobs through an abbreviation of their own.
pub struct BitWriter {
    pub out: Vec<u8>,
    acc: u64,
    nbits: u32,
    /// the open blocks: (outer abbreviation width, byte offset of the length word, blob abbreviation defined)
    blocks: Vec<(u32, usize, bool)>,
    width: u32,
}

impl BitWriter {
    pub fn new() -> BitWriter {
        BitWriter { out: Vec::new(), acc: 0, nbits: 0, blocks: Vec::new(), width: 2 }
    }

    pub fn fixed(&mut self, mut v: u64, mut w: u32) {
        // `acc` holds fewer than 8 bits between calls: 32 more always fit
        while w > 0 {
            let take = w.min(32);
            self.acc |= (v & ((1u64 << take) - 1)) << self.nbits;
            self.nbits += take;
            while self.nbits >= 8 {
                self.out.push(self.acc as u8);
                self.acc >>= 8;
                self.nbits -= 8;
            }
            v = if take < 64 { v >> take } else { 0 };
            w -= take;
        }
    }

    pub fn vbr(&mut self, mut v: u64, w: u32) {
        let hi = 1u64 << (w - 1);
        while v >= hi {
            self.fixed((v & (hi - 1)) | hi, w);
            v >>= w - 1;
        }
        self.fixed(v, w);
    }

    fn align32(&mut self) {
        let pad = (32 - (self.out.len() as u32 * 8 + self.nbits) % 32) % 32;
        self.fixed(0, pad);
    }

    pub fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.fixed(u64::from(x), 8);
        }
    }

    pub fn enter(&mut self, id: u64, width: u32) {
        self.fixed(ENTER_SUBBLOCK, self.width);
        self.vbr(id, 8);
        self.vbr(u64::from(width), 4);
        self.align32();
        let at = self.out.len();
        self.fixed(0, 32);
        self.blocks.push((self.width, at, false));
        self.width = width;
    }

    pub fn exit(&mut self) {
        self.fixed(END_BLOCK, self.width);
        self.align32();
        let (outer, at, _) = self.blocks.pop().expect("an open block");
        let words = ((self.out.len() - at - 4) / 4) as u32;
        self.out[at..at + 4].copy_from_slice(&words.to_le_bytes());
        self.width = outer;
    }

    pub fn record(&mut self, code: u64, ops: &[u64]) {
        self.fixed(UNABBREV_RECORD, self.width);
        self.vbr(code, 6);
        self.vbr(ops.len() as u64, 6);
        for &o in ops {
            self.vbr(o, 6);
        }
    }

    /// A record `[code, blob]`; its abbreviation is the block's first (id 4).
    pub fn blob(&mut self, code: u64, data: &[u8]) {
        let top = self.blocks.last_mut().expect("an open block");
        if !top.2 {
            top.2 = true;
            self.fixed(DEFINE_ABBREV, self.width);
            self.vbr(2, 5);
            self.fixed(1, 1);
            self.vbr(code, 8);
            self.fixed(0, 1);
            self.fixed(5, 3);
        }
        self.fixed(4, self.width);
        self.vbr(data.len() as u64, 6);
        self.align32();
        self.bytes(data);
        self.align32();
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.align32();
        self.out
    }
}

/// A signed value as LLVM writes it in a VBR field: the sign in the low bit.
pub fn signed(v: i64) -> u64 {
    if v >= 0 { (v as u64) << 1 } else { ((v.unsigned_abs()) << 1) | 1 }
}

pub fn unsigned_to_signed(v: u64) -> i64 {
    if v & 1 == 0 {
        (v >> 1) as i64
    } else if v == 1 {
        i64::MIN
    } else {
        -((v >> 1) as i64)
    }
}

#[derive(Clone, Debug)]
enum Op {
    Literal(u64),
    Fixed(u32),
    Vbr(u32),
    Array,
    Char6,
    Blob,
}

type Abbrev = Vec<Op>;

/// What `BitReader::next` finds in a block.
#[derive(Debug)]
pub enum Entry {
    /// a sub-block: `skip` it or `enter` it
    Block(u64),
    Record(Record),
    End,
}

#[derive(Debug, Clone)]
pub struct Record {
    pub code: u64,
    pub ops: Vec<u64>,
    pub blob: Option<Vec<u8>>,
}

pub struct BitReader<'b> {
    b: &'b [u8],
    pos: usize,
    width: u32,
    abbrevs: Vec<Abbrev>,
    /// the outer blocks' widths and abbreviations
    stack: Vec<(u32, Vec<Abbrev>)>,
    /// BLOCKINFO's abbreviations, by block id
    info: BTreeMap<u64, Vec<Abbrev>>,
    /// the id of the block a `next` entered last
    pub entered: Option<u64>,
}

impl<'b> BitReader<'b> {
    pub fn new(b: &'b [u8], start: usize) -> BitReader<'b> {
        BitReader { b, pos: start * 8, width: 2, abbrevs: Vec::new(), stack: Vec::new(), info: BTreeMap::new(), entered: None }
    }

    pub fn at_end(&self) -> bool {
        self.pos + 32 > self.b.len() * 8
    }

    pub fn fixed(&mut self, w: u32) -> Result<u64, Error> {
        if w == 0 {
            return Ok(0);
        }
        if self.pos + w as usize > self.b.len() * 8 {
            return err("unexpected end of the stream");
        }
        let mut v = 0u64;
        let mut got = 0u32;
        while got < w {
            let byte = self.b[self.pos / 8];
            let off = (self.pos % 8) as u32;
            let take = (8 - off).min(w - got);
            let bits = (u64::from(byte) >> off) & ((1u64 << take) - 1);
            v |= bits << got;
            got += take;
            self.pos += take as usize;
        }
        Ok(v)
    }

    pub fn vbr(&mut self, w: u32) -> Result<u64, Error> {
        let hi = 1u64 << (w - 1);
        let mut v = 0u64;
        let mut shift = 0u32;
        loop {
            let p = self.fixed(w)?;
            if shift < 64 {
                v |= (p & (hi - 1)) << shift;
            }
            if p & hi == 0 {
                return Ok(v);
            }
            shift += w - 1;
            if shift > 70 {
                return err("a VBR value too long");
            }
        }
    }

    fn align32(&mut self) {
        self.pos = self.pos.next_multiple_of(32);
    }

    /// The next entry in the current block; abbreviation definitions are taken in on the way.
    pub fn next(&mut self) -> Result<Entry, Error> {
        loop {
            let id = self.fixed(self.width)?;
            match id {
                END_BLOCK => {
                    self.align32();
                    if let Some((w, a)) = self.stack.pop() {
                        self.width = w;
                        self.abbrevs = a;
                    }
                    return Ok(Entry::End);
                }
                ENTER_SUBBLOCK => {
                    let bid = self.vbr(8)?;
                    return Ok(Entry::Block(bid));
                }
                DEFINE_ABBREV => {
                    let a = self.abbrev()?;
                    self.abbrevs.push(a);
                }
                UNABBREV_RECORD => {
                    let code = self.vbr(6)?;
                    let n = self.vbr(6)?;
                    let mut ops = Vec::with_capacity(n as usize);
                    for _ in 0..n {
                        ops.push(self.vbr(6)?);
                    }
                    return Ok(Entry::Record(Record { code, ops, blob: None }));
                }
                n => {
                    let Some(a) = self.abbrevs.get((n - 4) as usize).cloned() else { return err(format!("no abbreviation {n}")) };
                    return self.abbreviated(&a).map(Entry::Record);
                }
            }
        }
    }

    fn abbrev(&mut self) -> Result<Abbrev, Error> {
        let n = self.vbr(5)?;
        let mut ops = Vec::new();
        let mut i = 0;
        while i < n {
            if self.fixed(1)? == 1 {
                ops.push(Op::Literal(self.vbr(8)?));
            } else {
                ops.push(match self.fixed(3)? {
                    1 => Op::Fixed(self.vbr(5)? as u32),
                    2 => Op::Vbr(self.vbr(5)? as u32),
                    3 => Op::Array,
                    4 => Op::Char6,
                    5 => Op::Blob,
                    e => return err(format!("an abbreviation encoding {e}")),
                });
            }
            i += 1;
        }
        Ok(ops)
    }

    fn scalar(&mut self, op: &Op) -> Result<u64, Error> {
        Ok(match op {
            Op::Literal(v) => *v,
            Op::Fixed(w) => self.fixed(*w)?,
            Op::Vbr(w) => self.vbr(*w)?,
            Op::Char6 => {
                let c = self.fixed(6)? as u8;
                u64::from(match c {
                    0..=25 => b'a' + c,
                    26..=51 => b'A' + c - 26,
                    52..=61 => b'0' + c - 52,
                    62 => b'.',
                    _ => b'_',
                })
            }
            Op::Array | Op::Blob => return err("an array or blob inside an array"),
        })
    }

    fn abbreviated(&mut self, a: &Abbrev) -> Result<Record, Error> {
        let mut vals = Vec::new();
        let mut blob = None;
        let mut i = 0;
        while i < a.len() {
            match &a[i] {
                Op::Array => {
                    let n = self.vbr(6)?;
                    let elem = a.get(i + 1).cloned().ok_or_else(|| Error(String::from("llvm bitcode: an array without its element")))?;
                    for _ in 0..n {
                        vals.push(self.scalar(&elem)?);
                    }
                    i += 2;
                    continue;
                }
                Op::Blob => {
                    let n = self.vbr(6)? as usize;
                    self.align32();
                    let start = self.pos / 8;
                    if start + n > self.b.len() {
                        return err("a blob past the end");
                    }
                    blob = Some(self.b[start..start + n].to_vec());
                    self.pos = (start + n) * 8;
                    self.align32();
                }
                op => vals.push(self.scalar(op)?),
            }
            i += 1;
        }
        if vals.is_empty() {
            return err("an abbreviated record without a code");
        }
        let code = vals.remove(0);
        Ok(Record { code, ops: vals, blob })
    }

    /// Enters the block whose `Entry::Block` was just read.
    pub fn enter(&mut self, id: u64) -> Result<(), Error> {
        let w = self.vbr(4)? as u32;
        self.align32();
        let _len = self.fixed(32)?;
        self.stack.push((self.width, core::mem::take(&mut self.abbrevs)));
        self.width = w;
        self.abbrevs = self.info.get(&id).cloned().unwrap_or_default();
        self.entered = Some(id);
        if id == 0 {
            self.blockinfo()?;
        }
        Ok(())
    }

    /// Skips the block whose `Entry::Block` was just read.
    pub fn skip(&mut self) -> Result<(), Error> {
        let _w = self.vbr(4)?;
        self.align32();
        let len = self.fixed(32)? as usize;
        self.pos += len * 32;
        if self.pos > self.b.len() * 8 {
            return err("a block past the end");
        }
        Ok(())
    }

    /// BLOCKINFO (entered): its abbreviations go to the blocks `SETBID` names.
    fn blockinfo(&mut self) -> Result<(), Error> {
        let mut cur: Option<u64> = None;
        loop {
            let id = self.fixed(self.width)?;
            match id {
                END_BLOCK => {
                    self.align32();
                    let (w, a) = self.stack.pop().expect("BLOCKINFO's outer block");
                    self.width = w;
                    self.abbrevs = a;
                    return Ok(());
                }
                ENTER_SUBBLOCK => {
                    self.vbr(8)?;
                    self.skip()?;
                }
                DEFINE_ABBREV => {
                    let a = self.abbrev()?;
                    let Some(b) = cur else { return err("an abbreviation in BLOCKINFO before SETBID") };
                    self.info.entry(b).or_default().push(a);
                }
                UNABBREV_RECORD => {
                    let code = self.vbr(6)?;
                    let n = self.vbr(6)?;
                    let mut ops = Vec::new();
                    for _ in 0..n {
                        ops.push(self.vbr(6)?);
                    }
                    if code == 1 {
                        cur = ops.first().copied();
                    }
                }
                _ => return err("an abbreviated record in BLOCKINFO"),
            }
        }
    }
}
