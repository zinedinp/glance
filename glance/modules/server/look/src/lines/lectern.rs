//! Lectern: the book on it and the page it is open at.

use serde_json::json;

use crate::elements::{Element, Line, translate_with};
use crate::items::Stack;
use crate::nbt::{Compound, Tag};

/// The book, then the page (`page` counts from 0) of `pages` when known.
/// None without a book.
#[must_use]
pub fn lines(book: Option<Stack>, page: u32, pages: Option<usize>) -> Vec<Line> {
    let Some(book) = book else {
        return Vec::new();
    };
    let page = u64::from(page) + 1;
    let text = match pages.filter(|pages| *pages > 0) {
        Some(pages) => translate_with(
            "look.glance.lectern.page_of",
            vec![json!(page), json!(pages)],
        ),
        None => translate_with("look.glance.lectern.page", vec![json!(page)]),
    };
    vec![vec![Element::Item(book), Element::Text(text)]]
}

/// How many pages the saved `Book` has: a written or a writable book's
/// `pages`.
#[must_use]
pub fn pages(nbt: &Compound) -> Option<usize> {
    let components = nbt.compound("Book")?.compound("components")?;
    [
        "minecraft:written_book_content",
        "minecraft:writable_book_content",
    ]
    .iter()
    .find_map(|key| components.compound(key)?.list("pages"))
    .map(<[Tag]>::len)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{lines, pages};
    use crate::elements::{Element, NO_LINES};
    use crate::items::tests::of;
    use crate::nbt::{Compound, Tag};

    fn book(kind: &str, count: usize) -> Compound {
        let content = Compound(vec![(
            "pages".into(),
            Tag::List(vec![Tag::String("page".into()); count]),
        )]);
        let components = Compound(vec![(kind.into(), Tag::Compound(content))]);
        let book = Compound(vec![
            ("id".into(), Tag::String("minecraft:written_book".into())),
            ("components".into(), Tag::Compound(components)),
        ]);
        Compound(vec![("Book".into(), Tag::Compound(book))])
    }

    #[test]
    fn counts_the_pages() {
        assert_eq!(pages(&book("minecraft:written_book_content", 12)), Some(12));
        assert_eq!(pages(&book("minecraft:writable_book_content", 3)), Some(3));
        assert_eq!(pages(&Compound::default()), None);
    }

    #[test]
    fn shows_the_book_and_page() {
        let written = of("minecraft:written_book", 1);
        assert_eq!(
            lines(Some(written.clone()), 2, Some(12)),
            vec![vec![
                Element::Item(written.clone()),
                Element::Text(
                    json!({ "translate": "look.glance.lectern.page_of", "with": [3, 12] })
                ),
            ]]
        );
        assert_eq!(
            lines(Some(written.clone()), 0, None)[0][1],
            Element::Text(json!({ "translate": "look.glance.lectern.page", "with": [1] }))
        );
        assert_eq!(lines(None, 0, None), NO_LINES);
    }
}
