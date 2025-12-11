use memmap2::{MmapMut, MmapOptions};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

fn main() {
    println!("Hellman Table Storage");

    let table = HellmanTable::create(
        "hellman_table.bin",
        32,
        2u64.pow(12),
        [0u8; 16],
        2u64.pow(24),
    );

    match table {
        Ok(mut table) => {
            println!("Table created successfully!");
            println!("Record size: {} bytes", table.header.record_size());

            let record = Record::new(vec![0x01, 0x02, 0x03, 0x04], vec![0xFF, 0xFE, 0xFD, 0xFC]);

            if let Err(e) = table.write_record(0, &record) {
                eprintln!("Error writing record: {}", e);
            } else {
                println!("Record written successfully!");

                match table.read_record(0) {
                    Ok(read_record) => {
                        println!("Record read: {:?}", read_record);
                    }
                    Err(e) => eprintln!("Error reading record: {}", e),
                }
            }
        }
        Err(e) => eprintln!("Error creating table: {}", e),
    }
}
