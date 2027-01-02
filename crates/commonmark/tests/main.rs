//! The tests, built as one binary: each `tests/*.rs` file is a module.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    non_snake_case,
    reason = "test code; a panic is a test failure, and test names are PHPUnit's"
)]

mod support;

mod config_messages_test;

/// dflydev/dot-access-data tests.
mod dflydev {
    mod data_test;
    mod util_test;
}

/// league/config tests.
mod league_config {
    mod configuration_test;
    mod exception {
        mod invalid_configuration_exception_test;
    }
}

/// league/commonmark functional tests.
mod functional {
    mod extension {
        mod attributes {
            mod attribute_name_case_test;
            mod local_data_test;
            mod obfuscated_attribute_name_test;
        }
        mod autolink {
            mod autolink_xml_test;
            mod email_autolink_before_underscores_test;
            mod email_autolink_parser_test;
            mod url_autolink_parser_test;
        }
        mod common_mark {
            mod common_mark_core_extension_test;
            mod common_mark_xml_test;
        }
        mod default_attributes {
            mod attribute_callbacks;
            mod default_attributes_configuration_test;
            mod default_attributes_extension_test;
        }
        mod description_list {
            mod description_list_attributes_test;
            mod description_list_regression_test;
            mod description_list_spec_test;
        }
        mod disallowed_raw_html {
            mod disallowed_raw_html_extension_test;
        }
        mod emoji {
            mod emoji_extension_test;
            mod emoji_with_other_extensions_test;
            mod emoji_xml_test;
        }
        mod embed {
            mod bridge {
                mod oscarotero_embed_adapter_failure_test;
                mod oscarotero_embed_adapter_test;
            }
            mod embed_extension_test;
            mod max_embeds_test;
        }
        mod external_link {
            mod external_link_extension_test;
        }
        mod footnote;
        mod github_flavored_markdown_extension_test;
        mod front_matter_extension {
            mod front_matter_extension_test;
        }
        mod heading_permalink {
            mod heading_permalink_extension_test;
        }
        mod highlight {
            mod highlight_extension_test;
            mod highlight_xml_test;
        }
        mod inlines_only {
            mod inlines_only_functional_test;
        }
        mod mention {
            mod mention_extension_test;
            mod mention_parser_test;
        }
        mod normalize_headings {
            mod normalize_headings_extension_test;
        }
        mod smart_punct {
            mod smart_punct_functional_test;
            mod smart_punct_with_other_parsers_test;
            mod smart_punct_xml_test;
        }
        mod strikethrough {
            mod strikethrough_extension_test;
            mod strikethrough_xml_test;
        }
        mod table;
        mod table_of_contents;
        mod task_list {
            mod task_list_xml_test;
        }
    }
    mod cmark_regression_test;
    mod common_mark_js_regression_test;
    mod custom_list_markers_test;
    mod html_input_test;
    mod link_label_length_test;
    mod local_data_test;
    mod long_line_test;
    mod max_delimiters_per_line_test;
    mod maximum_nesting_level_test;
    mod pathological_test;
    mod safe_links_test;
    mod spec_test;
    mod delimiter {
        pub mod delimiter_processing_test;
        pub mod delimiter_without_index_test;
    }
}

/// league/commonmark unit tests.
mod unit {
    mod common_mark_converter_test;
    mod github_flavored_markdown_converter_test;
    mod markdown_converter_test;
    mod extension {
        mod attributes {
            mod event {
                mod attributes_listener_test;
            }
            mod util {
                mod attributes_helper_test;
            }
        }
        mod description_list {
            mod node {
                mod description_test;
            }
            mod renderer {
                mod description_list_renderer_test;
                mod description_renderer_test;
                mod description_term_renderer_test;
            }
        }
        mod disallowed_raw_html {
            mod disallowed_raw_html_renderer_test;
        }
        mod embed {
            mod domain_filtering_adapter_test;
            mod embed_parser_test;
            mod embed_processor_test;
            mod embed_renderer_test;
            mod embed_test;
            mod fake_adapter;
            mod limiting_adapter_test;
        }
        mod emoji {
            mod emoji_renderer_test;
            mod node {
                mod emoji_test;
            }
            mod provider {
                mod callback_emoji_provider_test;
                mod git_hub_emoji_provider_test;
            }
        }
        mod external_link {
            mod external_link_processor_test;
        }
        mod footnote {
            mod parser {
                mod footnote_start_parser_test;
            }
            mod renderer;
        }
        mod front_matter {
            mod data {
                mod symfony_yaml_front_matter_parser_test;
            }
            mod exception {
                mod invalid_front_matter_exception_test;
            }
            mod front_matter_parser_test;
            mod input {
                mod markdown_input_with_front_matter_test;
            }
            mod output {
                mod rendered_content_with_front_matter_test;
            }
        }
        mod heading_permalink {
            mod heading_permalink_processor_test;
        }
        mod highlight {
            mod mark_renderer_test;
            mod mark_test;
        }
        mod mention {
            mod generator {
                mod callback_generator_test;
                mod string_template_link_generator_test;
            }
            mod mention_test;
        }
        mod normalize_headings {
            mod normalize_headings_processor_test;
        }
        mod smart_punct {
            mod dash_parser_test;
            mod quote_processor_test;
            mod replace_unpaired_quotes_listener_test;
            mod smart_punct_extension_test;
        }
        mod strikethrough {
            mod strikethrough_renderer_test;
            mod strikethrough_test;
        }
        mod table {
            mod table_cell_renderer_test;
            mod table_cell_test;
            mod table_parser_test;
            mod table_renderer_test;
            mod table_row_renderer_test;
            mod table_section_renderer_test;
            mod table_section_test;
        }
        mod task_list {
            mod task_list_extension_test;
            mod task_list_item_marker_renderer_test;
            mod task_list_item_marker_test;
        }
        mod common_mark {
            mod node {
                mod block {
                    mod fenced_code_test;
                    mod heading_test;
                    mod html_block_test;
                    mod indented_code_test;
                    mod list_block_test;
                    mod list_item_test;
                }
                mod inline {
                    mod abstract_web_resource_test;
                    mod emphasis_test;
                    mod strong_test;
                }
            }
            mod parser {
                mod block {
                    mod code_block_fast_path_test;
                    mod fenced_code_parser_test;
                    mod indented_code_parser_test;
                    mod list_block_start_parser_test;
                    mod thematic_break_start_parser_test;
                }
                mod inline {
                    mod backtick_parser_test;
                }
            }
            mod renderer {
                mod block {
                    mod block_quote_renderer_test;
                    mod fenced_code_renderer_test;
                    mod heading_renderer_test;
                    mod html_block_renderer_test;
                    mod indented_code_renderer_test;
                    mod list_block_renderer_test;
                    mod list_item_renderer_test;
                    mod thematic_break_renderer_test;
                }
                mod inline {
                    mod code_renderer_test;
                    mod emphasis_renderer_test;
                    mod html_inline_renderer_test;
                    mod image_renderer_test;
                    mod link_renderer_test;
                    mod strong_renderer_test;
                }
            }
        }
    }
    mod environment {
        mod environment_test;
        mod fakes;
    }
    mod event {
        mod abstract_event_test;
        mod document_parsed_event_test;
        mod document_pre_parsed_event_test;
        mod document_pre_render_event_test;
        mod document_rendered_event_test;
        pub mod fake_event;
        mod support;
    }
    mod delimiter {
        mod delimiter_parser_test;
        mod delimiter_processor_collection_test;
        mod delimiter_stack_test;
        mod delimiter_test;
    }
    mod input {
        mod markdown_input_test;
    }
    mod normalizer {
        mod slug_normalizer_test;
        mod text_normalizer_test;
        mod unique_slug_normalizer_test;
    }
    mod output {
        mod rendered_content_test;
    }
    mod renderer {
        mod block {
            mod document_renderer_test;
            mod html_decorator_test;
            mod paragraph_renderer_test;
        }
        pub mod fake_child_node_renderer;
        mod html_renderer_test;
        mod inline {
            mod newline_renderer_test;
            mod text_renderer_test;
        }
    }
    mod reference {
        mod reference_map_test;
        mod reference_parser_test;
    }
    mod node {
        mod block {
            mod abstract_block_test;
            mod document_test;
        }
        mod inline {
            mod adjacent_text_merger_test;
        }
        mod node_iterator_test;
        mod node_test;
        mod node_walker_test;
        mod query_test;
        mod simple_node;
    }
    mod parser {
        mod cursor_test;
        mod inline {
            mod code_span_scanner_test;
            pub mod fake_inline_parser;
            mod inline_parser_match_test;
        }
        mod inline_parser_engine_test;
        mod markdown_parser_test;
    }
    mod xml {
        mod fallback_node_xml_recorded_test;
        mod fallback_node_xml_renderer_test;
        mod markdown_to_xml_converter_test;
    }
    mod util {
        mod array_collection_test;
        mod html5_entity_decoder_test;
        mod html_element_test;
        mod html_filter_test;
        mod link_parser_helper_test;
        mod prioritized_list_test;
        mod regex_helper_test;
        mod url_encoder_test;
        mod xml_test;
    }
}
