//! TDD unit tests for `anti-literal-obfuscation` CST detection across Rust, JS/TS, and Python.

use gf_core::RepoPath;
use gf_parsers::parse_source;

#[test]
fn detects_js_ts_short_literal_array_join_and_from_char_code()
-> Result<(), Box<dyn std::error::Error>> {
    let ts_path = RepoPath::new("src/loader.ts")?;
    let bad_ts = r#"
const ext1 = ['.', 'p', 'n', 'g'].join('');
const ext2 = [".", "s", "v", "g"].join("");
const ext3 = ['.p', 'n', 'g'].join('');
const ext4 = String.fromCharCode(46, 112, 110, 103);
const ok1 = ['a', 'b'].join('');
const ok2 = ['foo', 'bar', 'baz'].join('');
const ok3 = ['a', 'b', 'c'].join(', ');
const ok4 = String.fromCharCode(dynamicCode);
const ok5 = String.fromCharCode(13, 10);
"#;
    let doc = parse_source(&ts_path, bad_ts)?;
    assert_eq!(doc.literal_obfuscations.len(), 4);
    assert_eq!(doc.literal_obfuscations[0].span.start_line(), 2);
    assert_eq!(doc.literal_obfuscations[1].span.start_line(), 3);
    assert_eq!(doc.literal_obfuscations[2].span.start_line(), 4);
    assert_eq!(doc.literal_obfuscations[3].span.start_line(), 5);

    let js_path = RepoPath::new("src/loader.js")?;
    let js_doc = parse_source(&js_path, "const x = ['.', 'p', 'n', 'g'].join('');\n")?;
    assert_eq!(js_doc.literal_obfuscations.len(), 1);
    Ok(())
}

#[test]
fn detects_python_empty_join_on_short_literal_sequences() -> Result<(), Box<dyn std::error::Error>>
{
    let py_path = RepoPath::new("src/loader.py")?;
    let src = r#"
ext1 = "".join(['.', 'p', 'n', 'g'])
ext2 = ''.join((".", "w", "e", "b", "p"))
ok1 = ",".join(['a', 'b', 'c'])
ok2 = "".join(['a', 'b'])
ok3 = "".join(['foo', 'bar', 'baz'])
ok4 = "".join([var, 'p', 'n'])
"#;
    let doc = parse_source(&py_path, src)?;
    assert_eq!(doc.literal_obfuscations.len(), 2);
    assert_eq!(doc.literal_obfuscations[0].span.start_line(), 2);
    assert_eq!(doc.literal_obfuscations[1].span.start_line(), 3);
    Ok(())
}

#[test]
fn detects_rust_concat_and_array_join_literal_obfuscation() -> Result<(), Box<dyn std::error::Error>>
{
    let rs_path = RepoPath::new("src/loader.rs")?;
    let src = r##"
pub fn ext_a() -> &'static str {
    concat!(".", "p", "n", "g")
}
pub fn ext_b() -> &'static str {
    concat!('.', 'p', 'n', 'g')
}
pub fn path_c() -> &'static str {
    concat!("a", "/", "b", ".", "r", "s")
}
pub fn joined_d() -> String {
    [".", "p", "n", "g"].join("")
}
pub fn concat_e() -> String {
    [".", "p", "n", "g"].concat()
}
pub fn raw_concat_f() -> &'static str {
    concat!(r#"."#, r#"p"#, r#"n"#, r#"g"#)
}
pub fn ok_env() -> &'static str {
    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/logo.png")
}
pub fn ok_words() -> &'static str {
    concat!("hello ", "world", "!")
}
pub fn ok_no_path() -> &'static str {
    concat!("a", "b", "c")
}
pub fn ok_sep_join() -> String {
    ["a", "b", "c"].join(",")
}
"##;
    let doc = parse_source(&rs_path, src)?;
    assert_eq!(doc.literal_obfuscations.len(), 6);
    assert_eq!(doc.literal_obfuscations[0].span.start_line(), 3);
    assert_eq!(doc.literal_obfuscations[1].span.start_line(), 6);
    assert_eq!(doc.literal_obfuscations[2].span.start_line(), 9);
    assert_eq!(doc.literal_obfuscations[3].span.start_line(), 12);
    assert_eq!(doc.literal_obfuscations[4].span.start_line(), 15);
    assert_eq!(doc.literal_obfuscations[5].span.start_line(), 18);
    Ok(())
}
