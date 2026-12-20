//! TDD unit tests for Rust production vs terminal `#[cfg(test)]` line splitting.

use gf_core::RepoPath;
use gf_parsers::parse_source;

#[test]
fn splits_rust_production_and_terminal_cfg_test_lines() -> Result<(), Box<dyn std::error::Error>> {
    let path = RepoPath::new("src/demo.rs")?;
    let src = "\
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add(1, 2), 3);
    }
}
";
    let doc = parse_source(&path, src)?;
    assert_eq!(doc.total_lines, 13);
    assert_eq!(doc.prod_lines, Some(4));
    assert_eq!(doc.test_lines, Some(9));
    Ok(())
}

#[test]
fn non_terminal_cfg_test_or_plain_file_counts_all_as_prod() -> Result<(), Box<dyn std::error::Error>>
{
    let path = RepoPath::new("src/plain.rs")?;
    let plain = "pub fn x() -> u32 {\n    42\n}\n";
    let doc = parse_source(&path, plain)?;
    assert_eq!(doc.total_lines, 3);
    assert_eq!(doc.prod_lines, Some(3));
    assert_eq!(doc.test_lines, Some(0));

    let non_terminal = "\
#[cfg(test)]
mod early_tests {
    #[test]
    fn t() { assert_eq!(1, 1); }
}

pub fn after_tests() -> u32 {
    1
}
";
    let doc2 = parse_source(&path, non_terminal)?;
    assert_eq!(doc2.prod_lines, Some(doc2.total_lines));
    assert_eq!(doc2.test_lines, Some(0));
    Ok(())
}
