use std::fs;
use std::io;
use std::os::linux::fs::MetadataExt;
use std::os::unix::io::AsRawFd;
use thiserror::Error;

mod ioctl {
    use nix::{ioctl_none, ioctl_read_bad, request_code_none};

    ioctl_read_bad!(
        blksszget,
        request_code_none!(0x12, 104),
        ::std::os::raw::c_int
    );
    ioctl_none!(blkrrpart, 0x12, 95);
}

const S_IFMT: u32 = 0o170_000;
const S_IFBLK: u32 = 0o60_000;

#[derive(Debug, Error)]
pub enum BlockError {
    
    #[error("failed to get metadata of device fd")]
    Metadata(#[from] io::Error),
    
    #[error("failed to reload partition table of device")]
    RereadTable(#[from] nix::Error),
    
    #[error("failed to get the sector size of device: {0}")]
    GetSectorSize(nix::Error),
    
    #[error("invalid return value of ioctl ({0} != 0)")]
    InvalidReturnValue(i32),
    
    #[error("not a block device")]
    NotBlock,
}

pub fn reread_partition_table(file: &mut fs::File) -> Result<(), BlockError> { panic!("STUB: not implemented") }

pub fn get_sector_size(file: &mut fs::File) -> Result<u64, BlockError> { panic!("STUB: not implemented") }
