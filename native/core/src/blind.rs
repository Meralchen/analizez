//! Blind labels for group comparison.

pub fn label(index: usize) -> String {
    format!("Bild {:02}", index + 1)
}

pub fn group_code(index: usize) -> &'static str {
    if index % 2 == 0 {
        "A"
    } else {
        "B"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_hide_the_file_name() {
        assert_eq!(label(0), "Bild 01");
        assert_eq!(group_code(0), "A");
        assert_eq!(group_code(1), "B");
    }
}
