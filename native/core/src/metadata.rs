//! Scale hints from image metadata.
//!
//! Supports common EXIF pixel sizes and PNG pHYs. Broken metadata must never
//! stop the analysis, so every parser is best-effort.

use std::collections::HashSet;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct ScaleCandidate {
    pub um_per_px: f32,
    pub source: String,
    pub high_confidence: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Metadata {
    pub rows: Vec<(String, String)>,
    pub candidates: Vec<ScaleCandidate>,
    pub magnification: Option<f32>,
    /// OME `PhysicalSizeZ`, converted to micrometres.
    pub slice_um: Option<f32>,
}

pub fn read_metadata(path: &Path) -> Metadata {
    let mut out = Metadata::default();
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(_) => return out,
    };

    let mut texts: Vec<String> = Vec::new();

    let is_tiff = bytes.len() > 4
        && ((bytes[0] == b'I' && bytes[1] == b'I' && bytes[2] == 42 && bytes[3] == 0)
            || (bytes[0] == b'M' && bytes[1] == b'M' && bytes[2] == 0 && bytes[3] == 42));
    if is_tiff {
        read_ome(path, &mut out);
        read_exif(path, &mut out, &mut texts);
    } else if bytes.len() > 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        read_exif(path, &mut out, &mut texts);
    } else if bytes.len() > 8
        && bytes[0] == 0x89
        && bytes[1] == 0x50
        && bytes[2] == 0x4E
        && bytes[3] == 0x47
    {
        read_png(path, &mut out, &mut texts);
        // PNG files may also carry an eXIf block; try it quietly.
        read_exif(path, &mut out, &mut texts);
    }

    let text_copies = texts.clone();
    for text in &text_copies {
        for candidate in find_scale_in_text(text) {
            add_candidate(&mut out, candidate);
        }
        if out.magnification.is_none() {
            if let Some(value) = find_magnification(text) {
                out.magnification = Some(value);
            }
        }
    }

    let mut seen = HashSet::new();
    out.rows.retain(|(key, _)| seen.insert(key.clone()));
    out.candidates
        .sort_by_key(|candidate| if candidate.high_confidence { 0 } else { 1 });
    out
}

fn read_ome(path: &Path, out: &mut Metadata) {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(_) => return,
    };
    let text = String::from_utf8_lossy(&bytes);
    let start = match text.find("<OME") {
        Some(start) => start,
        None => return,
    };
    let end = text[start..]
        .find("</OME>")
        .map(|offset| start + offset + 6)
        .unwrap_or_else(|| (start + 200_000).min(text.len()));
    let xml = &text[start..end];
    match parse_ome_scale(xml) {
        Ok(Some(candidate)) => {
            out.rows.push((
                "OME-Maßstab".into(),
                format!("{:.5} µm/px ({})", candidate.um_per_px, candidate.source),
            ));
            add_candidate(out, candidate);
        }
        Ok(None) => {}
        Err(message) => {
            out.rows.push(("OME-Maßstab".into(), message));
        }
    }
    match parse_ome_slice(xml) {
        Ok(Some(value)) => {
            out.rows
                .push(("OME-Schichtdicke".into(), format!("{value:.4} µm")));
            out.slice_um = Some(value);
        }
        Ok(None) => {}
        Err(message) => {
            out.rows.push(("OME-Schichtdicke".into(), message));
        }
    }
}

/// Read `PhysicalSizeX/Y` from an OME-XML block. A missing or unknown unit is
/// an error, never a silent micrometre value.
pub fn parse_ome_scale(xml: &str) -> Result<Option<ScaleCandidate>, String> {
    let x = attribute(xml, "PhysicalSizeX");
    let y = attribute(xml, "PhysicalSizeY");
    let value = match x.or(y) {
        Some(value) => value,
        None => return Ok(None),
    };
    let value: f32 = value
        .parse()
        .map_err(|_| format!("OME-Maßstab ist keine Zahl: {value}"))?;
    if !(value > 0.0) || !value.is_finite() {
        return Err("OME-Maßstab ist ungültig.".to_string());
    }
    let unit = attribute(xml, "PhysicalSizeXUnit")
        .or_else(|| attribute(xml, "PhysicalSizeYUnit"));
    let unit = match unit {
        Some(unit) => unit,
        None => {
            return Err(
                "OME-Maßstab ohne Einheit. Bitte µm pro Pixel von Hand setzen.".to_string(),
            )
        }
    };
    let factor = unit_factor(&unit)?;
    let um_per_px = value * factor;
    if !(0.001..=200.0).contains(&um_per_px) {
        return Err(format!(
            "OME-Maßstab {value} {unit} liegt außerhalb des erwarteten Bereichs."
        ));
    }
    Ok(Some(ScaleCandidate {
        um_per_px,
        source: format!("OME: {value} {unit}/px"),
        high_confidence: true,
    }))
}

/// Read `PhysicalSizeZ` (slice thickness) from OME-XML. A missing unit is an
/// error, never a silent micrometre value.
pub fn parse_ome_slice(xml: &str) -> Result<Option<f32>, String> {
    let value = match attribute(xml, "PhysicalSizeZ") {
        Some(value) => value,
        None => return Ok(None),
    };
    let value: f32 = value
        .parse()
        .map_err(|_| format!("OME-Schichtdicke ist keine Zahl: {value}"))?;
    if !(value > 0.0) || !value.is_finite() {
        return Err("OME-Schichtdicke ist ungültig.".to_string());
    }
    let unit = attribute(xml, "PhysicalSizeZUnit")
        .ok_or_else(|| "OME-Schichtdicke ohne Einheit.".to_string())?;
    let um = value * unit_factor(&unit)?;
    if !(0.01..=1000.0).contains(&um) {
        return Err(format!("OME-Schichtdicke {value} {unit} liegt außerhalb des erwarteten Bereichs."));
    }
    Ok(Some(um))
}

fn unit_factor(unit: &str) -> Result<f32, String> {
    match unit.trim().to_ascii_lowercase().as_str() {
        "µm" | "μm" | "um" => Ok(1.0),
        "nm" => Ok(0.001),
        "mm" => Ok(1000.0),
        "m" => Ok(1_000_000.0),
        "inch" | "in" => Ok(25_400.0),
        other => Err(format!(
            "OME-Einheit „{other}“ ist unbekannt. Bitte µm von Hand setzen."
        )),
    }
}

fn attribute(xml: &str, name: &str) -> Option<String> {
    let pattern = format!("{name}=\"");
    let start = xml.find(&pattern)? + pattern.len();
    let rest = &xml[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn read_exif(path: &Path, out: &mut Metadata, texts: &mut Vec<String>) {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return,
    };
    let mut reader = BufReader::new(file);
    let exif = match exif::Reader::new().read_from_container(&mut reader) {
        Ok(exif) => exif,
        Err(_) => return,
    };

    let mut x_resolution: Option<f32> = None;
    let mut resolution_unit = String::new();
    let mut pixel_x: Option<u32> = None;
    let mut pixel_y: Option<u32> = None;

    for field in exif.fields() {
        let display = field.display_value().with_unit(&exif).to_string();
        let text = display.trim().to_string();
        if text.is_empty() {
            continue;
        }

        match field.tag {
            exif::Tag::ImageDescription => {
                out.rows.push(("Beschreibung".into(), text.clone()));
                texts.push(text);
            }
            exif::Tag::Make => {
                out.rows.push(("Kamera".into(), text.clone()));
                texts.push(text);
            }
            exif::Tag::Model => {
                out.rows.push(("Modell".into(), text.clone()));
                texts.push(text);
            }
            exif::Tag::Software => {
                out.rows.push(("Software".into(), text.clone()));
                texts.push(text);
            }
            exif::Tag::DateTimeOriginal | exif::Tag::DateTime => {
                if !out.rows.iter().any(|(key, _)| key == "Aufgenommen") {
                    out.rows.push(("Aufgenommen".into(), text));
                }
            }
            exif::Tag::LensModel => {
                out.rows.push(("Objektiv".into(), text));
            }
            exif::Tag::UserComment => {
                out.rows.push(("Kommentar".into(), text.clone()));
                texts.push(text);
            }
            exif::Tag::Copyright => {
                out.rows.push(("Copyright".into(), text));
            }
            exif::Tag::XResolution => {
                x_resolution = parse_first_number(&text);
            }
            exif::Tag::ResolutionUnit => {
                resolution_unit = text;
            }
            exif::Tag::PixelXDimension => {
                pixel_x = parse_first_number(&text).map(|value| value as u32);
            }
            exif::Tag::PixelYDimension => {
                pixel_y = parse_first_number(&text).map(|value| value as u32);
            }
            _ => {}
        }
    }

    if let (Some(x), Some(y)) = (pixel_x, pixel_y) {
        out.rows.push(("Pixelmaße".into(), format!("{x} × {y}")));
    }

    if let Some(x) = x_resolution {
        if x > 0.0 {
            let lower = resolution_unit.to_lowercase();
            let (unit_name, factor) = if lower.contains("inch") || lower.contains("zoll") {
                ("inch", 25_400.0f32)
            } else if lower.contains("centimeter") || lower.contains("cm") {
                ("cm", 10_000.0f32)
            } else {
                ("Einheit", 0.0f32)
            };
            out.rows.push((
                "Auflösung".into(),
                format!("{} px pro {}", trim_number(x), unit_name),
            ));
            if factor > 0.0 {
                let um_per_px = factor / x;
                if (0.01..=200.0).contains(&um_per_px) {
                    add_candidate(
                        out,
                        ScaleCandidate {
                            um_per_px,
                            source: format!(
                                "Datei-Auflösung: {} px pro {}",
                                trim_number(x),
                                unit_name
                            ),
                            high_confidence: false,
                        },
                    );
                }
            }
        }
    }
}

fn read_png(path: &Path, out: &mut Metadata, texts: &mut Vec<String>) {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return,
    };
    let decoder = png::Decoder::new(file);
    let reader = match decoder.read_info() {
        Ok(reader) => reader,
        Err(_) => return,
    };
    let info = reader.info();

    if let Some(dims) = info.pixel_dims {
        if matches!(dims.unit, png::Unit::Meter) && dims.xppu > 0 {
            let ppm = dims.xppu;
            let um_per_px = 1_000_000.0 / ppm as f32;
            out.rows.push((
                "PNG-Auflösung".into(),
                format!("{} px pro Meter", ppm),
            ));
            if (0.01..=200.0).contains(&um_per_px) {
                add_candidate(
                    out,
                    ScaleCandidate {
                        um_per_px,
                        source: format!("PNG-Auflösung: {} px/m", ppm),
                        high_confidence: false,
                    },
                );
            }
        }
    }

    for chunk in &info.uncompressed_latin1_text {
        let text = chunk.text.clone();
        out.rows.push((chunk.keyword.clone(), text.clone()));
        texts.push(text);
    }
    for chunk in &info.utf8_text {
        let text = match chunk.get_text() {
            Ok(text) => text,
            Err(_) => continue,
        };
        out.rows.push((chunk.keyword.clone(), text.clone()));
        texts.push(text);
    }
}

fn add_candidate(out: &mut Metadata, candidate: ScaleCandidate) {
    if !(candidate.um_per_px > 0.0) || !candidate.um_per_px.is_finite() {
        return;
    }
    if let Some(existing) = out
        .candidates
        .iter_mut()
        .find(|item| (item.um_per_px - candidate.um_per_px).abs() < 1e-9)
    {
        if candidate.high_confidence && !existing.high_confidence {
            existing.source = candidate.source;
            existing.high_confidence = true;
        }
        return;
    }
    out.candidates.push(candidate);
}

fn find_scale_in_text(text: &str) -> Vec<ScaleCandidate> {
    let normalized = text.replace('\0', " ").replace(',', ".");
    let tokens: Vec<String> = normalized
        .split(|c: char| {
            c.is_whitespace()
                || matches!(
                    c,
                    '/' | '=' | ':' | ';' | '(' | ')' | '[' | ']' | '"' | '\'' | '|'
                )
        })
        .filter(|token| !token.is_empty())
        .map(|token| token.to_lowercase())
        .collect();

    let mut result = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        let value = match token.parse::<f32>() {
            Ok(value) => value,
            Err(_) => continue,
        };
        let unit = match tokens.get(index + 1) {
            Some(unit) => unit,
            None => continue,
        };
        let multiplier = if unit.contains("nm") {
            0.001
        } else if unit.contains("µm") || unit.contains("μm") || unit == "um" {
            1.0
        } else {
            continue;
        };
        let um = value * multiplier;
        if !(0.001..=100.0).contains(&um) || !um.is_finite() {
            continue;
        }

        let start = index.saturating_sub(4);
        let end = (index + 5).min(tokens.len());
        let context = tokens[start..end].join(" ");
        let has_scale_context = context.contains("px")
            || context.contains("pixel")
            || context.contains("bildpunkt")
            || context.contains("auflösung")
            || context.contains("aufloesung")
            || context.contains("resolution")
            || context.contains("pixelgröße")
            || context.contains("pixelgroesse");
        if !has_scale_context {
            continue;
        }

        let source: String = text.trim().chars().take(90).collect();
        result.push(ScaleCandidate {
            um_per_px: um,
            source: format!("Bilddetails: „{source}“"),
            high_confidence: true,
        });
    }
    result
}

fn find_magnification(text: &str) -> Option<f32> {
    let tokens: Vec<String> = text
        .split(|c: char| {
            c.is_whitespace()
                || matches!(
                    c,
                    '/' | '=' | ':' | ';' | '(' | ')' | '[' | ']' | '"' | '\'' | '|'
                )
        })
        .filter(|token| !token.is_empty())
        .map(|token| token.to_lowercase())
        .collect();

    for (index, token) in tokens.iter().enumerate() {
        let stripped = token
            .strip_suffix('x')
            .or_else(|| token.strip_suffix('×'));
        let number = match stripped {
            Some(value) => value.parse::<u32>().ok(),
            None => token.parse::<u32>().ok(),
        };
        if let Some(number) = number {
            if (1..=999).contains(&number) {
                if stripped.is_some() {
                    return Some(number as f32);
                }
                if let Some(next) = tokens.get(index + 1) {
                    if next.starts_with('x') || next.starts_with('×') {
                        return Some(number as f32);
                    }
                }
            }
        }
    }
    None
}

fn parse_first_number(text: &str) -> Option<f32> {
    let mut current = String::new();
    for character in text.chars() {
        if character.is_ascii_digit() || character == '.' || character == ',' || character == '-' {
            current.push(if character == ',' { '.' } else { character });
        } else if !current.is_empty() {
            break;
        }
    }
    current.parse::<f32>().ok()
}

fn trim_number(value: f32) -> String {
    let text = format!("{value:.4}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_is_empty_and_safe() {
        let metadata = read_metadata(Path::new("/definitely/not/here/analizez.png"));
        assert!(metadata.rows.is_empty());
        assert!(metadata.candidates.is_empty());
        assert!(metadata.magnification.is_none());
    }

    #[test]
    fn reads_text_scale_and_magnification() {
        let scale = find_scale_in_text("Pixel size: 0,5 µm/px, 40x");
        assert!(scale.iter().any(|item| (item.um_per_px - 0.5).abs() < 1e-6));
        assert_eq!(find_magnification("Objektiv 40x / 0.95"), Some(40.0));
    }

    #[test]
    fn reads_ome_physical_size() {
        let xml = r#"<OME><Image><Pixels PhysicalSizeX="0.25" PhysicalSizeXUnit="µm" PhysicalSizeY="0.25" PhysicalSizeYUnit="µm"/></Image></OME>"#;
        let candidate = parse_ome_scale(xml).unwrap().unwrap();
        assert!((candidate.um_per_px - 0.25).abs() < 1e-6);
        assert!(candidate.high_confidence);
    }

    #[test]
    fn ome_without_unit_is_an_error() {
        let xml = r#"<OME><Pixels PhysicalSizeX="0.25"/></OME>"#;
        let error = parse_ome_scale(xml).unwrap_err();
        assert!(error.contains("ohne Einheit"));
    }

    #[test]
    fn ome_nanometres_are_converted() {
        let xml = r#"<OME><Pixels PhysicalSizeX="250" PhysicalSizeXUnit="nm"/></OME>"#;
        let candidate = parse_ome_scale(xml).unwrap().unwrap();
        assert!((candidate.um_per_px - 0.25).abs() < 1e-6);
    }

    #[test]
    fn reads_ome_slice_thickness() {
        let xml = r#"<OME><Pixels PhysicalSizeZ="1.5" PhysicalSizeZUnit="µm"/></OME>"#;
        assert_eq!(parse_ome_slice(xml).unwrap(), Some(1.5));
    }

    #[test]
    fn ome_slice_without_unit_is_an_error() {
        let xml = r#"<OME><Pixels PhysicalSizeZ="1.5"/></OME>"#;
        assert!(parse_ome_slice(xml).unwrap_err().contains("ohne Einheit"));
    }

    #[test]
    fn does_not_panic_on_a_broken_png() {
        let path = std::env::temp_dir().join(format!(
            "analizez-broken-{}.png",
            std::process::id()
        ));
        let _ = std::fs::write(&path, b"\x89PNG\r\n\x1a\nbroken");
        let metadata = read_metadata(&path);
        let _ = std::fs::remove_file(&path);
        assert!(metadata.candidates.is_empty());
    }
}
