use memmap2::MmapMut;

pub const HTBL: &'static [u8; 4] = b"HTBL";

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Header {
    pub magic: [u8; 4],            // "HTBL"
    pub version: u16,              // 2
    pub hash_output_bits: u16,     // output size of hash in bits
    pub chain_length: u64,         // t
    pub reduction_param: [u8; 16], // R-function parameters
    pub chain_count: u64,          // number of chains (m)
    pub offset_records: u64,       // offset of table records
    pub reserved: u64,             // padding / future expansion
}

#[derive(Clone, Debug)]
pub struct Record<const N: usize> {
    pub start_point: [u8; N],
    pub end_point: [u8; N],
}

pub struct HellmanTable {
    pub header: Header,
    pub(crate) mmap: MmapMut,
}
