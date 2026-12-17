//! Image header and dimension readers for visual evidence.
//!
//! PNG validation reads the 8-byte signature and the IHDR width and height at
//! offsets 16 and 20 (big-endian `u32`). SVG validation reads the root
//! element's `width` and `height`, or the `viewBox` width and height when the
//! attributes are absent. The canonical reference extension selects the
//! expected format; content is validated, never trusted from the file name.

use std::path::Path;

use anyhow::{Result, bail};

use crate::visual::paths::ReferenceExtension;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// The parsed pixel dimensions of a visual evidence image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageHeader {
    pub width: u32,
    pub height: u32,
}

impl ImageHeader {
    /// Read and validate the image header at `path` using the expected format.
    pub fn read(path: &Path, extension: ReferenceExtension) -> Result<Self> {
        let bytes = std::fs::read(path).map_err(|error| anyhow::anyhow!("read image: {error}"))?;
        Self::from_bytes(extension, &bytes)
    }

    /// Parse the image header from bytes using the expected format.
    pub fn from_bytes(extension: ReferenceExtension, bytes: &[u8]) -> Result<Self> {
        if bytes.is_empty() {
            bail!("image file is empty");
        }
        match extension {
            ReferenceExtension::Png => Self::parse_png(bytes),
            ReferenceExtension::Svg => Self::parse_svg(bytes),
        }
    }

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

    /// Parse an SVG root element's width and height, or its viewBox.
    pub fn parse_svg(bytes: &[u8]) -> Result<Self> {
        let text = std::str::from_utf8(bytes).map_err(|_| anyhow::anyhow!("SVG is not UTF-8"))?;
        let mut reader = quick_xml::Reader::from_str(text);
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(element))
                | Ok(quick_xml::events::Event::Empty(element)) => {
                    if element.local_name().as_ref() != "svg" {
                        bail!("SVG root element is not <svg>");
                    }
                    return svg_dimensions(&element);
                }
                Ok(quick_xml::events::Event::Eof) => bail!("SVG has no root element"),
                Ok(_) => continue,
                Err(error) => bail!("invalid SVG: {error}"),
            }
        }
    }
}

fn svg_dimensions(element: &quick_xml::events::BytesStart<'_>) -> Result<ImageHeader> {
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut view_box: Option<String> = None;
    for attribute in element.attributes() {
        let attribute =
            attribute.map_err(|error| anyhow::anyhow!("invalid SVG attribute: {error}"))?;
        let value = attribute
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(|error| anyhow::anyhow!("invalid SVG attribute value: {error}"))?;
        match attribute.key.local_name().as_ref() {
            "width" => width = parse_dimension(&value),
            "height" => height = parse_dimension(&value),
            "viewBox" => view_box = Some(value.into_owned()),
            _ => {}
        }
    }
    if let (Some(width), Some(height)) = (width, height) {
        return Ok(ImageHeader { width, height });
    }
    if let Some(view_box) = view_box {
        let numbers: Vec<&str> = view_box
            .split(|character: char| character.is_whitespace() || character == ',')
            .filter(|part| !part.is_empty())
            .collect();
        if numbers.len() == 4
            && let (Some(width), Some(height)) =
                (parse_dimension(numbers[2]), parse_dimension(numbers[3]))
        {
            return Ok(ImageHeader { width, height });
        }
        bail!("SVG viewBox does not carry positive width and height");
    }
    bail!("SVG root element has no width and height or viewBox")
}

fn parse_dimension(text: &str) -> Option<u32> {
    let trimmed = text.trim();
    let trimmed = trimmed.strip_suffix("px").unwrap_or(trimmed).trim();
    let value: f64 = trimmed.parse().ok()?;
    if !value.is_finite() || value <= 0.0 || value.fract() != 0.0 || value > f64::from(u32::MAX) {
        return None;
    }
    Some(value as u32)
}
