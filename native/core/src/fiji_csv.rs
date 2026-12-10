//! Read a Fiji/ImageJ result table for comparison in the app.

#[derive(Clone, Debug, Default)]
pub struct FijiTable {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub diameters: Vec<f32>,
    pub areas: Vec<f32>,
}

impl FijiTable {
    pub fn column_values(&self, index: usize) -> Vec<f32> {
        self.rows
            .iter()
            .filter_map(|row| row.get(index).and_then(|value| number(value)))
            .collect()
    }

    pub fn numeric_columns(&self) -> Vec<usize> {
        (0..self.header.len())
            .filter(|index| !self.column_values(*index).is_empty())
            .collect()
    }
}

pub fn parse(text: &str) -> Result<FijiTable, String> {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let header_line = lines.next().ok_or("Die Fiji-Tabelle ist leer.")?;
    let separator = if header_line.contains(';') {
        ';'
    } else if header_line.contains('\t') {
        '\t'
    } else {
        ','
    };
    let header: Vec<String> = header_line
        .split(separator)
        .map(|value| value.trim().trim_matches('"').to_string())
        .collect();
    let diameter_index = header.iter().position(|name| {
        let lower = name.to_ascii_lowercase();
        lower.contains("durchmesser") || lower.contains("diameter") || lower == "d_eq"
    });
    let area_index = header.iter().position(|name| {
        name.to_ascii_lowercase().contains("area") || name.to_ascii_lowercase().contains("fläche")
    });
    if diameter_index.is_none() && area_index.is_none() {
        return Err("Keine Spalte für Durchmesser oder Fläche gefunden.".to_string());
    }
    let mut table = FijiTable {
        header,
        ..Default::default()
    };
    for line in lines {
        let fields: Vec<String> = line
            .split(separator)
            .map(|value| value.trim().trim_matches('"').to_string())
            .collect();
        if let Some(index) = diameter_index {
            if let Some(value) = fields.get(index).and_then(|value| number(value)) {
                table.diameters.push(value);
            }
        }
        if let Some(index) = area_index {
            if let Some(value) = fields.get(index).and_then(|value| number(value)) {
                table.areas.push(value);
            }
        }
        table.rows.push(fields);
    }
    if table.diameters.is_empty() && table.areas.is_empty() {
        return Err("Die Fiji-Tabelle enthält keine Zahlen.".to_string());
    }
    Ok(table)
}

fn number(value: &str) -> Option<f32> {
    let cleaned = value.trim().trim_matches('"').replace(',', ".");
    cleaned
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_semicolon_table_with_comma_decimals() {
        let text = "Label;Area;Durchmesser\n1;12,5;4,2\n2;20,0;5,1\n";
        let table = parse(text).unwrap();
        assert_eq!(table.diameters, vec![4.2, 5.1]);
        assert_eq!(table.areas, vec![12.5, 20.0]);
        assert_eq!(table.rows.len(), 2);
        assert_eq!(table.column_values(1), vec![12.5, 20.0]);
    }

    #[test]
    fn finds_numeric_columns() {
        let table = parse("Label;Area;Durchmesser;Gruppe\n1;12,5;4,2;A\n2;20;5,1;B\n").unwrap();
        assert_eq!(table.numeric_columns(), vec![0, 1, 2]);
    }

    #[test]
    fn rejects_a_table_without_measurements() {
        assert!(parse("Label;Wert\n1;2\n").is_err());
    }
}
