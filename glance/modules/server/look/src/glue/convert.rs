//! Lines in the WIT's terms.

use pumpkin_mod_server::look::{self, Element};

use crate::elements::{self, COLUMNS};
use crate::items::Stack;

/// A line for the host.
pub fn line(line: elements::Line) -> look::Line {
    line.into_iter().map(element).collect()
}

fn element(element: elements::Element) -> Element {
    match element {
        elements::Element::Text(text) => Element::Text(text.to_string()),
        elements::Element::Item(stack) => Element::Item(item(stack)),
        elements::Element::Items(stacks) => Element::Items(look::Items {
            items: stacks.into_iter().map(item).collect(),
            columns: COLUMNS,
        }),
        elements::Element::Progress { share, text } => Element::Progress(look::Progress {
            value: share,
            text: Some(text.to_string()),
            color: None,
        }),
        elements::Element::Icon(sprite) => Element::Icon(sprite),
    }
}

fn item(stack: Stack) -> look::Item {
    look::Item {
        id: stack.id,
        count: stack.count,
    }
}
