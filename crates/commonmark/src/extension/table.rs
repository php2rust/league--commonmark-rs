//! `TableExtension`: GitHub-flavored Markdown tables.
//!
//! Upstream: league/commonmark src/Extension/Table/TableExtension.php

#![expect(
    clippy::disallowed_types,
    reason = "parsers and renderers are shared like PHP objects by the environment"
)]

pub mod node;
pub mod parser;
pub mod renderer;

use std::rc::Rc;

use php2rs_compatibility_tools::value::{PhpArray, Value, ops};

use self::node::{TABLE, TABLE_CELL, TABLE_ROW, TABLE_SECTION};
pub use self::node::{Table, TableCell, TableRow, TableSection};
pub use self::parser::{DEFAULT_MAX_AUTOCOMPLETED_CELLS, TableParser, TableStartParser};
pub use self::renderer::{
    TableCellRenderer, TableRenderer, TableRowRenderer, TableSectionRenderer,
};
use crate::config::{Configuration, Expect};
use crate::environment::{Environment, ExtensionInterface};
use crate::exception::Result;
use crate::renderer::{HtmlDecorator, SharedNodeRenderer, string_option};
use crate::util::html_element::attributes_from_array;

/// `TableExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TableExtension;

fn attributes(name: &str, value: &str) -> PhpArray {
    let mut attributes = PhpArray::new();
    attributes.insert(name, Value::from(value));
    attributes
}

impl ExtensionInterface for TableExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        let attribute_array_schema = || {
            Expect::array_of_keyed(
                Expect::r#type("string|string[]|bool"), // attribute value(s)
                Expect::string(),                       // attribute name
            )
            .merge_defaults(false)
        };

        builder.add_schema(
            "table",
            Expect::structure([
                (
                    "wrap",
                    Expect::structure([
                        ("enabled", Expect::bool().default(false)),
                        ("tag", Expect::string().default("div")),
                        ("attributes", Expect::array_of(Expect::string())),
                    ]),
                ),
                (
                    "alignment_attributes",
                    Expect::structure([
                        (
                            "left",
                            attribute_array_schema().default(attributes("align", "left")),
                        ),
                        (
                            "center",
                            attribute_array_schema().default(attributes("align", "center")),
                        ),
                        (
                            "right",
                            attribute_array_schema().default(attributes("align", "right")),
                        ),
                    ]),
                ),
                (
                    "max_autocompleted_cells",
                    Expect::int()
                        .min(0.0)
                        .default(DEFAULT_MAX_AUTOCOMPLETED_CELLS),
                ),
            ]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let configuration = environment.get_configuration();

        let mut table_renderer: SharedNodeRenderer = Rc::new(TableRenderer);
        if configuration.get("table/wrap/enabled")?.is_truthy() {
            let tag = string_option(&configuration, "table/wrap/tag")?;
            let wrap_attributes = match configuration.get("table/wrap/attributes")? {
                Value::Array(attributes) => attributes_from_array(&attributes),
                _ => Vec::new(),
            };
            table_renderer = Rc::new(HtmlDecorator::new(
                table_renderer,
                &tag,
                wrap_attributes,
                false,
            ));
        }

        let max_autocompleted_cells =
            ops::to_int(&configuration.get("table/max_autocompleted_cells")?);
        let alignment_attributes = match configuration.get("table/alignment_attributes")? {
            Value::Array(attributes) => attributes,
            _ => PhpArray::new(),
        };

        environment
            .add_block_start_parser(Rc::new(TableStartParser::new(max_autocompleted_cells)), 0)?
            .add_renderer(TABLE, table_renderer, 0)?
            .add_renderer(TABLE_SECTION, Rc::new(TableSectionRenderer), 0)?
            .add_renderer(TABLE_ROW, Rc::new(TableRowRenderer), 0)?
            .add_renderer(
                TABLE_CELL,
                Rc::new(TableCellRenderer::new(alignment_attributes)),
                0,
            )?;

        Ok(())
    }
}
