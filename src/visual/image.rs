//! PNG header and dimension reader for visual evidence.
//!
//! PNG validation reads the 8-byte signature and the IHDR width and height at
//! offsets 16 and 20 (big-endian `u32`). Content is validated, never trusted
//! from the file name.

use anyhow::{Result, bail};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// The parsed pixel dimensions of a visual evidence image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageHeader {
    pub width: u32,
    pub height: u32,
}

impl ImageHeader {
    /// Parse a PNG signature and IHDR width and height.
    pub fn parse_png(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 8 || bytes[..8] != PNG_SIGNATURE {
            bail!("invalid PNG signature");
        }
        if bytes.len() < 24 {
            bail!("truncated PNG header");
        }
        if &bytes[12..16] != b"IHDR" {
            bail!("PNG is missing its IHDR chunk");
        }
        let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        if width == 0 || height == 0 {
            bail!("PNG dimensions must be positive");
        }
        Ok(Self { width, height })
    }
}
