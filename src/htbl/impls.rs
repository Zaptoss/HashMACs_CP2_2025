use memmap2::MmapOptions;
use std::fs::OpenOptions;
use std::io;
use std::path::Path;

use crate::htbl::types::HTBL;

use super::types::{Header, HellmanTable, Record};

impl Header {
    pub const SIZE: usize = 56; // header size in bytes

    pub fn new(
        hash_output_bits: u16,
        chain_length: u64,
        reduction_param: [u8; 16],
        chain_count: u64,
    ) -> Self {
        Header {
            magic: *HTBL,
            version: 2,
            hash_output_bits,
            chain_length,
            reduction_param,
            chain_count,
            offset_records: Self::SIZE as u64,
            reserved: 0,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        bytes.extend_from_slice(&self.magic);
        bytes.extend_from_slice(&self.version.to_le_bytes());
        bytes.extend_from_slice(&self.hash_output_bits.to_le_bytes());
        bytes.extend_from_slice(&self.chain_length.to_le_bytes());
        bytes.extend_from_slice(&self.reduction_param);
        bytes.extend_from_slice(&self.chain_count.to_le_bytes());
        bytes.extend_from_slice(&self.offset_records.to_le_bytes());
        bytes.extend_from_slice(&self.reserved.to_le_bytes());
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() < Self::SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid header size",
            ));
        }

        let mut magic = [0u8; 4];
        magic.copy_from_slice(&bytes[0..4]);

        if &magic != HTBL {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid magic number",
            ));
        }

        let version = u16::from_le_bytes([bytes[4], bytes[5]]);
        let hash_output_bits = u16::from_le_bytes([bytes[6], bytes[7]]);
        let chain_length = u64::from_le_bytes(bytes[8..16].try_into().unwrap());

        let mut reduction_param = [0u8; 16];
        reduction_param.copy_from_slice(&bytes[16..32]);

        let chain_count = u64::from_le_bytes(bytes[32..40].try_into().unwrap());
        let offset_records = u64::from_le_bytes(bytes[40..48].try_into().unwrap());
        let reserved = u64::from_le_bytes(bytes[48..56].try_into().unwrap());

        Ok(Header {
            magic,
            version,
            hash_output_bits,
            chain_length,
            reduction_param,
            chain_count,
            offset_records,
            reserved,
        })
    }

    /// record_size calculated as hash_output_size // 8 aligned as 4 byte and multiplied by 2
    pub fn record_size(&self) -> usize {
        let hash_bytes = (self.hash_output_bits as usize + 7) / 8;
        let aligned_hash_bytes = (hash_bytes + 3) / 4 * 4;
        aligned_hash_bytes * 2 // start_point + end_point
    }
}

impl<const N: usize> Record<N> {
    pub fn new(start_point: [u8; N], end_point: [u8; N]) -> Self {
        Self {
            start_point,
            end_point,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(N * 2);
        bytes.extend_from_slice(&self.start_point);
        bytes.extend_from_slice(&self.end_point);
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() < N * 2 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid record size",
            ));
        }

        let mut start_point = [0u8; N];
        let mut end_point = [0u8; N];
        start_point.copy_from_slice(&bytes[..N]);
        end_point.copy_from_slice(&bytes[N..N * 2]);

        Ok(Record {
            start_point,
            end_point,
        })
    }

    pub const fn size() -> usize {
        N * 2
    }
}

impl HellmanTable {
    pub fn create<P: AsRef<Path>>(
        path: P,
        hash_output_bits: u16,
        chain_length: u64,
        reduction_param: [u8; 16],
        chain_count: u64,
    ) -> io::Result<Self> {
        let header = Header::new(hash_output_bits, chain_length, reduction_param, chain_count);
        let record_size = header.record_size();
        let total_size = Header::SIZE + (record_size * chain_count as usize);

        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)?;

        file.set_len(total_size as u64)?;

        let mut mmap = unsafe { MmapOptions::new().map_mut(&file)? };

        // Записуємо хедер
        mmap[..Header::SIZE].copy_from_slice(&header.to_bytes());
        mmap.flush()?;

        Ok(HellmanTable { header, mmap })
    }

    pub fn open<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;

        let mmap = unsafe { MmapOptions::new().map_mut(&file)? };

        if mmap.len() < Header::SIZE {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "File too small"));
        }

        let header = Header::from_bytes(&mmap[..Header::SIZE])?;

        Ok(HellmanTable { header, mmap })
    }

    pub fn write_record<const N: usize>(
        &mut self,
        index: u64,
        record: &Record<N>,
    ) -> io::Result<()> {
        if index >= self.header.chain_count {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Index out of bounds",
            ));
        }

        let record_size = self.header.record_size();
        if Record::<N>::size() != record_size {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Record size mismatch",
            ));
        }

        let offset = (self.header.offset_records as usize) + (index as usize * record_size);

        if offset + record_size > self.mmap.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Record exceeds file size",
            ));
        }

        let record_bytes = record.to_bytes();
        self.mmap[offset..offset + record_size].copy_from_slice(&record_bytes);

        Ok(())
    }

    pub fn read_record<const N: usize>(&mut self, index: u64) -> io::Result<Record<N>> {
        if index >= self.header.chain_count {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Index out of bounds",
            ));
        }

        let record_size = self.header.record_size();
        if Record::<N>::size() != record_size {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Record size mismatch",
            ));
        }

        let offset = (self.header.offset_records as usize) + (index as usize * record_size);

        if offset + record_size > self.mmap.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Record exceeds file size",
            ));
        }

        Record::from_bytes(&self.mmap[offset..offset + record_size])
    }

    pub fn read_all_records<const N: usize>(&mut self) -> io::Result<Vec<Record<N>>> {
        let mut records = Vec::with_capacity(self.header.chain_count as usize);

        for i in 0..self.header.chain_count {
            records.push(self.read_record(i)?);
        }

        Ok(records)
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.mmap.flush()
    }

    pub fn get_mmap_slice(&self, index: u64) -> Option<&[u8]> {
        if index >= self.header.chain_count {
            return None;
        }

        let record_size = self.header.record_size();
        let offset = (self.header.offset_records as usize) + (index as usize * record_size);

        if offset + record_size > self.mmap.len() {
            return None;
        }

        Some(&self.mmap[offset..offset + record_size])
    }
}
