//! Minimal XLSX writer without extra crates.
//!
//! The workbook contains one worksheet. Text is written as `inlineStr`, numbers
//! as `<v>`. The ZIP container uses stored entries (no compression), so Excel
//! and LibreOffice open the file directly.

use std::path::Path;

#[derive(Clone, Debug)]
pub enum Cell {
    Text(String),
    Number(f64),
}

impl From<&str> for Cell {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<String> for Cell {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<f64> for Cell {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

/// Write a one-sheet workbook. Column widths follow the longest text in each column.
pub fn write(
    path: &Path,
    sheet: &str,
    headers: &[String],
    rows: &[Vec<Cell>],
) -> Result<(), String> {
    if headers.is_empty() {
        return Err("Die Tabelle hat keine Spalten.".to_string());
    }
    let sheet = sheet_name(sheet);
    let mut sheet_xml = String::new();
    sheet_xml.push_str(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">",
    );
    sheet_xml.push_str(&format!(
        "<dimension ref=\"A1:{}{}\"/>",
        column_name(headers.len() - 1),
        rows.len() + 1
    ));
    sheet_xml.push_str(
        "<sheetViews><sheetView workbookViewId=\"0\"><pane ySplit=\"1\" topLeftCell=\"A2\" activePane=\"bottomLeft\" state=\"frozen\"/></sheetView></sheetViews>",
    );
    sheet_xml.push_str("<sheetFormatPr defaultRowHeight=\"15\"/>");
    sheet_xml.push_str("<cols>");
    for index in 0..headers.len() {
        let mut width = headers[index].chars().count() as f32 + 2.0;
        for row in rows {
            if let Some(Cell::Text(text)) = row.get(index) {
                width = width.max(text.chars().count() as f32 + 2.0);
            }
        }
        let width = width.clamp(8.0, 42.0);
        sheet_xml.push_str(&format!(
            "<col min=\"{}\" max=\"{}\" width=\"{:.1}\" customWidth=\"1\"/>",
            index + 1,
            index + 1,
            width
        ));
    }
    sheet_xml.push_str("</cols><sheetData>");
    sheet_xml.push_str("<row r=\"1\">");
    for (index, header) in headers.iter().enumerate() {
        sheet_xml.push_str(&cell_xml(index, 1, &Cell::Text(header.clone()), true));
    }
    sheet_xml.push_str("</row>");
    for (row_index, row) in rows.iter().enumerate() {
        let number = row_index + 2;
        sheet_xml.push_str(&format!("<row r=\"{number}\">"));
        for (column, cell) in row.iter().enumerate().take(headers.len()) {
            sheet_xml.push_str(&cell_xml(column, number, cell, false));
        }
        sheet_xml.push_str("</row>");
    }
    sheet_xml.push_str("</sheetData></worksheet>");

    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
        <Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>\
        <Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>\
        </Types>";
    let root_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
        </Relationships>";
    let workbook = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
         xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
         <sheets><sheet name=\"{}\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>",
        xml_escape(&sheet)
    );
    let workbook_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/>\
        <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\
        </Relationships>";
    let styles = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
        <styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
        <fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font>\
        <font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts>\
        <fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill>\
        <fill><patternFill patternType=\"solid\"><fgColor rgb=\"FFEFEFEA\"/><bgColor indexed=\"64\"/></patternFill></fill></fills>\
        <borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>\
        <cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\
        <cellXfs count=\"2\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/>\
        <xf numFmtId=\"0\" fontId=\"1\" fillId=\"1\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyFill=\"1\"/></cellXfs>\
        </styleSheet>";

    let mut zip = Zip::new();
    zip.add("[Content_Types].xml", content_types.as_bytes());
    zip.add("_rels/.rels", root_rels.as_bytes());
    zip.add("xl/workbook.xml", workbook.as_bytes());
    zip.add("xl/_rels/workbook.xml.rels", workbook_rels.as_bytes());
    zip.add("xl/styles.xml", styles.as_bytes());
    zip.add("xl/worksheets/sheet1.xml", sheet_xml.as_bytes());
    let bytes = zip.finish();
    std::fs::write(path, bytes).map_err(|error| format!("XLSX speichern fehlgeschlagen: {error}"))
}

fn cell_xml(column: usize, row: usize, cell: &Cell, header: bool) -> String {
    let reference = format!("{}{}", column_name(column), row);
    let style = if header { " s=\"1\"" } else { "" };
    match cell {
        Cell::Number(value) if value.is_finite() => {
            format!("<c r=\"{reference}\"{style}><v>{value}</v></c>")
        }
        Cell::Number(_) => format!("<c r=\"{reference}\"{style}/>"),
        Cell::Text(text) => format!(
            "<c r=\"{reference}\" t=\"inlineStr\"{style}><is><t xml:space=\"preserve\">{}</t></is></c>",
            xml_escape(text)
        ),
    }
}

fn column_name(mut index: usize) -> String {
    let mut name = String::new();
    loop {
        name.insert(0, (b'A' + (index % 26) as u8) as char);
        if index < 26 {
            break;
        }
        index = index / 26 - 1;
    }
    name
}

fn sheet_name(value: &str) -> String {
    let mut name: String = value
        .chars()
        .filter(|character| !matches!(character, '[' | ']' | ':' | '*' | '?' | '/' | '\\'))
        .take(31)
        .collect();
    name = name.trim().to_string();
    if name.is_empty() {
        name = "Tabelle".to_string();
    }
    name
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

struct Zip {
    data: Vec<u8>,
    central: Vec<u8>,
    count: usize,
}

impl Zip {
    fn new() -> Self {
        Self {
            data: Vec::new(),
            central: Vec::new(),
            count: 0,
        }
    }

    fn add(&mut self, name: &str, content: &[u8]) {
        let offset = self.data.len() as u32;
        let crc = crc32(content);
        let size = content.len() as u32;
        let name_bytes = name.as_bytes();
        self.data.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        self.data.extend_from_slice(&20u16.to_le_bytes());
        self.data.extend_from_slice(&0x0800u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&crc.to_le_bytes());
        self.data.extend_from_slice(&size.to_le_bytes());
        self.data.extend_from_slice(&size.to_le_bytes());
        self.data
            .extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(name_bytes);
        self.data.extend_from_slice(content);

        self.central
            .extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        self.central.extend_from_slice(&20u16.to_le_bytes());
        self.central.extend_from_slice(&20u16.to_le_bytes());
        self.central.extend_from_slice(&0x0800u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&crc.to_le_bytes());
        self.central.extend_from_slice(&size.to_le_bytes());
        self.central.extend_from_slice(&size.to_le_bytes());
        self.central
            .extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u32.to_le_bytes());
        self.central.extend_from_slice(&offset.to_le_bytes());
        self.central.extend_from_slice(name_bytes);
        self.count += 1;
    }

    fn finish(mut self) -> Vec<u8> {
        let directory_offset = self.data.len() as u32;
        let directory_size = self.central.len() as u32;
        self.data.extend_from_slice(&self.central);
        self.data.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data
            .extend_from_slice(&(self.count as u16).to_le_bytes());
        self.data
            .extend_from_slice(&(self.count as u16).to_le_bytes());
        self.data.extend_from_slice(&directory_size.to_le_bytes());
        self.data.extend_from_slice(&directory_offset.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in data {
        crc ^= *byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("analizez-xlsx-{}-{name}", std::process::id()))
    }

    #[test]
    fn writes_a_workbook_with_text_and_numbers() {
        let file = path("objects.xlsx");
        let headers = vec![
            "Nr.".to_string(),
            "Durchmesser µm".to_string(),
            "Gruppe".to_string(),
        ];
        let rows = vec![
            vec![
                Cell::Number(1.0),
                Cell::Number(12.5),
                Cell::Text("A".to_string()),
            ],
            vec![
                Cell::Number(2.0),
                Cell::Number(7.25),
                Cell::Text("B & C".to_string()),
            ],
        ];
        write(&file, "Objekte", &headers, &rows).expect("xlsx");
        let bytes = std::fs::read(&file).expect("read");
        assert!(bytes.starts_with(b"PK"));
        assert!(bytes.len() > 1024);
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("xl/worksheets/sheet1.xml"));
        assert!(text.contains("Objekte"));
        assert!(text.contains("12.5"));
        assert!(text.contains("B &amp; C"));
        assert!(text.contains("Durchmesser µm"));
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn sanitises_sheet_names_and_escapes_xml() {
        assert_eq!(sheet_name(""), "Tabelle");
        assert_eq!(sheet_name("A/B:C*D?E[F]"), "ABCDEF");
        assert_eq!(xml_escape("a<b&c\"d"), "a&lt;b&amp;c&quot;d");
        assert_eq!(column_name(0), "A");
        assert_eq!(column_name(25), "Z");
        assert_eq!(column_name(26), "AA");
    }

    #[test]
    fn empty_headers_are_an_error() {
        let file = path("empty.xlsx");
        assert!(write(&file, "Leer", &[], &[]).is_err());
        assert!(!file.exists());
    }

    #[test]
    fn numbers_are_written_as_values_and_nan_as_empty_cell() {
        let file = path("numbers.xlsx");
        let headers = vec!["x".to_string()];
        write(
            &file,
            "Zahlen",
            &headers,
            &[vec![Cell::Number(3.5)], vec![Cell::Number(f64::NAN)]],
        )
        .expect("xlsx");
        let text = String::from_utf8_lossy(&std::fs::read(&file).expect("read")).to_string();
        assert!(text.contains("<v>3.5</v>"));
        assert!(text.contains("<c r=\"A3\"/>"));
        let _ = std::fs::remove_file(file);
    }
}
