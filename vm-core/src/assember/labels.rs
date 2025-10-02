//! Label resolution for Y86-64 assembly

use std::collections::HashMap;

/// Label table mapping label names to addresses
pub type LabelTable = HashMap<String, usize>;

/// Check if a line contains a label definition (ends with :)
pub fn is_label_definition(line: &str) -> bool {
    line.trim().ends_with(':') && !line.trim().starts_with('.')
}

/// Extract label name from a label definition line
pub fn extract_label_name(line: &str) -> String {
    line.trim().trim_end_matches(':').to_string()
}

/// Check if a string is a label reference (starts with $ but contains letters)
pub fn is_label_reference(s: &str) -> bool {
    let trimmed = s.trim_start_matches('$').trim_end_matches(',');
    
    // Empty string is not a label
    if trimmed.is_empty() {
        return false;
    }
    
    // If it starts with 0x, it's a hex number, not a label
    if trimmed.starts_with("0x") || trimmed.starts_with("0X") {
        return false;
    }
    
    // If it starts with a digit or minus, try to parse as number
    if trimmed.chars().next().map_or(false, |c| c.is_ascii_digit() || c == '-') {
        // If it can be parsed as a number, it's not a label
        if trimmed.parse::<i64>().is_ok() {
            return false;
        }
    }
    
    // Must start with a letter or underscore and contain only alphanumeric or underscore
    let first_char = trimmed.chars().next().unwrap();
    (first_char.is_alphabetic() || first_char == '_') &&
        trimmed.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// Resolve a label to its address
pub fn resolve_label(label_ref: &str, labels: &LabelTable) -> Result<i64, String> {
    let label_name = label_ref.trim_start_matches('$').trim_end_matches(',');
    
    labels.get(label_name)
        .map(|&addr| addr as i64)
        .ok_or_else(|| format!("Undefined label: {}", label_name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_label_definition() {
        assert!(is_label_definition("main:"));
        assert!(is_label_definition("  loop:  "));
        assert!(is_label_definition("start_func:"));
        assert!(!is_label_definition("halt"));
        assert!(!is_label_definition(".pos 0x100"));
    }

    #[test]
    fn test_extract_label_name() {
        assert_eq!(extract_label_name("main:"), "main");
        assert_eq!(extract_label_name("  loop:  "), "loop");
        assert_eq!(extract_label_name("start_func:"), "start_func");
    }

    #[test]
    fn test_is_label_reference() {
        assert!(is_label_reference("$main"));
        assert!(is_label_reference("$loop"));
        assert!(is_label_reference("$start_func"));
        assert!(!is_label_reference("$42"));
        assert!(!is_label_reference("$0x100"));
        assert!(!is_label_reference("$0xFF"));
        assert!(!is_label_reference("$123"));
    }

    #[test]
    fn test_resolve_label() {
        let mut labels = LabelTable::new();
        labels.insert("main".to_string(), 0x100);
        labels.insert("loop".to_string(), 0x200);

        assert_eq!(resolve_label("$main", &labels), Ok(0x100));
        assert_eq!(resolve_label("$loop", &labels), Ok(0x200));
        assert!(resolve_label("$unknown", &labels).is_err());
    }
}

