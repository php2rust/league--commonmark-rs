//! The table of contents functional tests, and the configuration that
//! their fixtures' front matter holds.
//!
//! Upstream: none

mod table_of_contents_extension_test;
mod table_of_contents_xml_test;

/// The YAML front matter of a fixture, as JSON.
pub fn front_matter(test_name: &str) -> &'static str {
    match test_name {
        "custom-class" => r#"{"table_of_contents": {"html_class": "markdown-toc"}}"#,
        "max-placeholder-entries" => {
            r#"{"table_of_contents": {"position": "placeholder", "placeholder": "[TOC]", "max_placeholder_entries": 4}}"#
        }
        "min-max" => {
            r#"{"table_of_contents": {"min_heading_level": 2, "max_heading_level": 5}}"#
        }
        "position-before-headings" => {
            r#"{"table_of_contents": {"position": "before-headings"}}"#
        }
        "position-placeholder-missing"
        | "position-placeholder-multiple"
        | "position-placeholder-with-no-toc" => {
            r#"{"table_of_contents": {"position": "placeholder", "placeholder": "[TOC]"}}"#
        }
        "position-top" => r#"{"table_of_contents": {"position": "top"}}"#,
        "style-bullet" => r#"{"table_of_contents": {"style": "bullet"}}"#,
        "style-ordered" => r#"{"table_of_contents": {"style": "ordered"}}"#,
        "weird-as-is" => r#"{"table_of_contents": {"normalize": "as-is"}}"#,
        "weird-flattened" => r#"{"table_of_contents": {"normalize": "flat"}}"#,
        "weird-relative" => r#"{"table_of_contents": {"normalize": "relative"}}"#,
        _ => "[]",
    }
}
