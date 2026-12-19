//! Durable visual design tokens validation.
//!
//! `docs/design/tokens.json` is read-only input: validation never writes the
//! file, so a refused token document leaves its bytes unchanged.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Result, bail};
use serde_json::Value;

use crate::config::user_interfaces::{UserInterface, UserInterfaces};
use crate::visual::VisualFinding;
use crate::visual::paths::{CellSize, PixelSize};

/// The project-relative path of the durable token document.
pub const TOKENS_PATH: &str = "docs/design/tokens.json";

/// One TUI screen capture size pairing its terminal cell grid with its PNG
/// image pixel dimensions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalCaptureSize {
    pub cells: CellSize,
    pub pixels: PixelSize,
}

/// One declared screen capture key with the pixel size expected in its PNG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredScreenSize {
    pub interface: UserInterface,
    /// Canonical path key: viewport pixels for web, terminal cells for tui.
    pub size: String,
    pub pixels: PixelSize,
}

/// Parsed and validated design tokens.
#[derive(Debug, Clone, Default)]
pub struct VisualTokens {
    web: Vec<PixelSize>,
    tui: Vec<TerminalCaptureSize>,
}

impl VisualTokens {
    /// Parse and validate `docs/design/tokens.json`.
    ///
    /// Returns the first named token-key refusal when the document is missing
    /// or malformed. Required default sizes depend on the project declaration
    /// and are checked by [`VisualTokens::validate`].
    pub fn load(project_root: &Path) -> Result<Self> {
        let path = project_root.join(TOKENS_PATH);
        if !path.is_file() {
            bail!("{TOKENS_PATH} is required for a declared web or tui project");
        }
        let content = std::fs::read_to_string(&path)
            .map_err(|error| anyhow::anyhow!("read '{TOKENS_PATH}': {error}"))?;
        let document: Value = serde_json::from_str(&content)
            .map_err(|error| anyhow::anyhow!("{TOKENS_PATH} is not valid JSON: {error}"))?;
        let errors = validate_document(&document);
        if !errors.is_empty() {
            bail!("{}", errors.join("; "));
        }
        parse_valid_document(&document).ok_or_else(|| anyhow::anyhow!("{TOKENS_PATH} is invalid"))
    }

    /// Validate the token document for the effective declaration.
    pub fn validate(project_root: &Path, interfaces: &UserInterfaces) -> Vec<VisualFinding> {
        if !interfaces.has_visual_interface() {
            return Vec::new();
        }
        let path = project_root.join(TOKENS_PATH);
        if !path.is_file() {
            return vec![finding(format!(
                "{TOKENS_PATH} is required for a declared web or tui project"
            ))];
        }
        let content = match std::fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) => {
                return vec![finding(format!("read '{TOKENS_PATH}': {error}"))];
            }
        };
        let document: Value = match serde_json::from_str(&content) {
            Ok(document) => document,
            Err(error) => {
                return vec![finding(format!("{TOKENS_PATH} is not valid JSON: {error}"))];
            }
        };
        let errors = validate_document(&document);
        if !errors.is_empty() {
            return errors.into_iter().map(finding).collect();
        }
        let tokens = match parse_valid_document(&document) {
            Some(tokens) => tokens,
            None => return vec![finding(format!("{TOKENS_PATH} is invalid"))],
        };
        let mut findings = Vec::new();
        for interface in [UserInterface::Web, UserInterface::Tui] {
            if !interfaces.contains(interface) {
                continue;
            }
            let missing: Vec<&str> = if interface == UserInterface::Web {
                ["360x780", "1920x1080"]
                    .into_iter()
                    .filter(|required| {
                        PixelSize::parse(required).is_none_or(|size| !tokens.web.contains(&size))
                    })
                    .collect()
            } else {
                ["80x24", "120x40"]
                    .into_iter()
                    .filter(|required| {
                        CellSize::parse(required).is_none_or(|cells| {
                            !tokens.tui.iter().any(|entry| entry.cells == cells)
                        })
                    })
                    .collect()
            };
            if !missing.is_empty() {
                findings.push(finding(format!(
                    "token key 'screen_capture_sizes' for {} is missing required screen capture size(s): {}",
                    interface.as_str(),
                    missing.join(", ")
                )));
            }
        }
        findings
    }

    /// The declared capture sizes for every effective `web` and `tui`
    /// interface, with the canonical path key and expected PNG pixels.
    pub fn declared_sizes(&self, interfaces: &UserInterfaces) -> Vec<DeclaredScreenSize> {
        let mut sizes = Vec::new();
        for interface in [UserInterface::Web, UserInterface::Tui] {
            if !interfaces.contains(interface) {
                continue;
            }
            if interface == UserInterface::Web {
                sizes.extend(self.web.iter().map(|pixels| DeclaredScreenSize {
                    interface,
                    size: pixels.to_string(),
                    pixels: *pixels,
                }));
            } else {
                sizes.extend(self.tui.iter().map(|entry| DeclaredScreenSize {
                    interface,
                    size: entry.cells.to_string(),
                    pixels: entry.pixels,
                }));
            }
        }
        sizes
    }

    /// Resolve one canonical path key for the effective interfaces.
    pub fn resolve_declared(
        &self,
        interfaces: &UserInterfaces,
        size: &str,
    ) -> Option<DeclaredScreenSize> {
        self.declared_sizes(interfaces)
            .into_iter()
            .find(|declared| declared.size == size)
    }

    /// Resolve a TUI cell grid key to its declared PNG pixel size.
    pub fn pixel_size_for_tui_cells(&self, cells: &str) -> Option<PixelSize> {
        self.tui
            .iter()
            .find(|entry| entry.cells.to_string() == cells)
            .map(|entry| entry.pixels)
    }
}

fn finding(message: String) -> VisualFinding {
    VisualFinding {
        path: TOKENS_PATH.to_string(),
        message,
    }
}

fn validate_document(document: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(root) = document.as_object() else {
        return vec![format!("{TOKENS_PATH} must contain a JSON object")];
    };

    let mut colors = BTreeMap::new();
    match root.get("color") {
        Some(Value::Object(entries)) => {
            for (role, value) in entries {
                match value.as_str().and_then(parse_hex_color) {
                    Some(_) => {
                        colors.insert(role.clone(), value.as_str().unwrap_or_default().to_string());
                    }
                    None => errors.push(format!(
                        "token key 'color' value for role '{role}' must be a CSS hex color (#rgb or #rrggbb)"
                    )),
                }
            }
        }
        Some(_) => errors.push(
            "token key 'color' must be an object mapping role names to CSS hex colors (#rgb or #rrggbb)"
                .to_string(),
        ),
        None => errors.push("token key 'color' is required".to_string()),
    }

    match root.get("spacing") {
        Some(Value::Array(values)) => {
            for value in values {
                match value.as_f64() {
                    Some(number) if number >= 0.0 => {}
                    _ => errors.push(
                        "token key 'spacing' values must be non-negative numbers".to_string(),
                    ),
                }
            }
        }
        _ => {
            errors.push("token key 'spacing' must be an array of non-negative numbers".to_string())
        }
    }

    match root.get("typography") {
        Some(Value::Array(values)) => {
            for value in values {
                match value.as_f64() {
                    Some(number) if number > 0.0 => {}
                    _ => {
                        errors.push(
                            "token key 'typography' values must be positive numbers".to_string(),
                        );
                    }
                }
            }
        }
        _ => errors.push("token key 'typography' must be an array of positive numbers".to_string()),
    }

    match root.get("motion") {
        Some(Value::Object(motion)) => match motion.get("reduced_motion") {
            Some(Value::String(value)) if !value.trim().is_empty() => {}
            Some(_) => errors
                .push("token key 'motion.reduced_motion' must be a non-empty string".to_string()),
            None => errors.push("token key 'motion.reduced_motion' is required".to_string()),
        },
        _ => errors.push("token key 'motion.reduced_motion' is required".to_string()),
    }

    match root.get("contrast") {
        Some(Value::Array(pairs)) => {
            for pair in pairs {
                validate_contrast_pair(pair, &colors, &mut errors);
            }
        }
        _ => errors.push("token key 'contrast' must be an array of contrast pairs".to_string()),
    }

    validate_screen_capture_sizes(root.get("screen_capture_sizes"), &mut errors);

    errors
}

fn validate_contrast_pair(
    pair: &Value,
    colors: &BTreeMap<String, String>,
    errors: &mut Vec<String>,
) {
    let Some(pair) = pair.as_object() else {
        errors.push("token key 'contrast' entries must be objects".to_string());
        return;
    };
    let foreground = pair.get("foreground").and_then(Value::as_str);
    let background = pair.get("background").and_then(Value::as_str);
    let minimum = pair.get("minimum").and_then(Value::as_f64);
    let (Some(foreground), Some(background), Some(minimum)) = (foreground, background, minimum)
    else {
        errors.push(
            "token key 'contrast' entries require 'foreground', 'background', and 'minimum'"
                .to_string(),
        );
        return;
    };
    if minimum <= 0.0 {
        errors.push("token key 'contrast' minimum must be positive".to_string());
        return;
    }
    let Some(foreground_color) = colors
        .get(foreground)
        .and_then(|value| parse_hex_color(value))
    else {
        errors.push(format!(
            "token key 'contrast' references unknown color role '{foreground}'"
        ));
        return;
    };
    let Some(background_color) = colors
        .get(background)
        .and_then(|value| parse_hex_color(value))
    else {
        errors.push(format!(
            "token key 'contrast' references unknown color role '{background}'"
        ));
        return;
    };
    let ratio = contrast_ratio(foreground_color, background_color);
    if ratio + f64::EPSILON < minimum {
        errors.push(format!(
            "token key 'contrast' pair '{foreground}' on '{background}' has contrast ratio {ratio:.2} below minimum {minimum}"
        ));
    }
}

fn validate_screen_capture_sizes(value: Option<&Value>, errors: &mut Vec<String>) {
    let Some(Value::Object(sizes)) = value else {
        errors.push(
            "token key 'screen_capture_sizes' must be an object keyed by web and/or tui"
                .to_string(),
        );
        return;
    };
    for (interface, entries) in sizes {
        if interface != "web" && interface != "tui" {
            errors.push(format!(
                "token key 'screen_capture_sizes' has unknown interface key '{interface}'; use web or tui"
            ));
            continue;
        }
        let Some(entries) = entries.as_array() else {
            errors.push(format!(
                "token key 'screen_capture_sizes' entry for {interface} must be an array"
            ));
            continue;
        };
        if interface == "web" {
            for entry in entries {
                let Some(text) = entry.as_str() else {
                    errors.push(
                        "token key 'screen_capture_sizes' entry for web must be a '<width>x<height>' string"
                            .to_string(),
                    );
                    continue;
                };
                if PixelSize::parse(text).is_none() {
                    errors.push(format!(
                        "token key 'screen_capture_sizes' entry '{text}' for web must match '<width>x<height>' with positive integers"
                    ));
                }
            }
        } else {
            for entry in entries {
                let Some(object) = entry.as_object() else {
                    errors.push(
                        "token key 'screen_capture_sizes' entry for tui must be an object with 'cells' and 'pixels' strings"
                            .to_string(),
                    );
                    continue;
                };
                for key in object.keys() {
                    if key != "cells" && key != "pixels" {
                        errors.push(format!(
                            "token key 'screen_capture_sizes' entry for tui has unknown key '{key}'; use 'cells' and 'pixels'"
                        ));
                    }
                }
                match object.get("cells") {
                    None => errors.push(
                        "token key 'screen_capture_sizes' entry for tui is missing 'cells'"
                            .to_string(),
                    ),
                    Some(Value::String(text)) => {
                        if CellSize::parse(text).is_none() {
                            errors.push(format!(
                                "token key 'screen_capture_sizes' entry cells '{text}' for tui must match '<cols>x<rows>' with positive integers"
                            ));
                        }
                    }
                    Some(_) => errors.push(
                        "token key 'screen_capture_sizes' entry cells for tui must be a '<cols>x<rows>' string"
                            .to_string(),
                    ),
                }
                match object.get("pixels") {
                    None => errors.push(
                        "token key 'screen_capture_sizes' entry for tui is missing 'pixels'"
                            .to_string(),
                    ),
                    Some(Value::String(text)) => {
                        if PixelSize::parse(text).is_none() {
                            errors.push(format!(
                                "token key 'screen_capture_sizes' entry pixels '{text}' for tui must match '<width>x<height>' with positive integers"
                            ));
                        }
                    }
                    Some(_) => errors.push(
                        "token key 'screen_capture_sizes' entry pixels for tui must be a '<width>x<height>' string"
                            .to_string(),
                    ),
                }
            }
        }
    }
}

fn parse_valid_document(document: &Value) -> Option<VisualTokens> {
    let root = document.as_object()?;
    let mut web = Vec::new();
    let mut tui = Vec::new();
    for (interface, entries) in root.get("screen_capture_sizes")?.as_object()? {
        let entries = entries.as_array()?;
        match interface.as_str() {
            "web" => {
                for entry in entries {
                    web.push(PixelSize::parse(entry.as_str()?)?);
                }
            }
            "tui" => {
                for entry in entries {
                    let object = entry.as_object()?;
                    let cells = CellSize::parse(object.get("cells")?.as_str()?)?;
                    let pixels = PixelSize::parse(object.get("pixels")?.as_str()?)?;
                    tui.push(TerminalCaptureSize { cells, pixels });
                }
            }
            _ => return None,
        }
    }
    Some(VisualTokens { web, tui })
}

fn parse_hex_color(text: &str) -> Option<(u8, u8, u8)> {
    let digits = text.strip_prefix('#')?;
    match digits.len() {
        3 => {
            let mut values = [0u8; 3];
            for (index, byte) in digits.bytes().enumerate() {
                let value = hex_digit(byte)?;
                values[index] = value * 17;
            }
            Some((values[0], values[1], values[2]))
        }
        6 => {
            let mut values = [0u8; 3];
            for (index, chunk) in digits.as_bytes().chunks_exact(2).enumerate() {
                values[index] = hex_digit(chunk[0])? * 16 + hex_digit(chunk[1])?;
            }
            Some((values[0], values[1], values[2]))
        }
        _ => None,
    }
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn relative_luminance((red, green, blue): (u8, u8, u8)) -> f64 {
    fn channel(value: u8) -> f64 {
        let value = f64::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(red) + 0.7152 * channel(green) + 0.0722 * channel(blue)
}

fn contrast_ratio(first: (u8, u8, u8), second: (u8, u8, u8)) -> f64 {
    let first = relative_luminance(first);
    let second = relative_luminance(second);
    let (lighter, darker) = if first >= second {
        (first, second)
    } else {
        (second, first)
    };
    (lighter + 0.05) / (darker + 0.05)
}
