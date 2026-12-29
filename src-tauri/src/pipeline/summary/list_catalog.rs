//! Source side of the next General list. No requests or delivery in this slice.
use super::coherent::page_furniture::{Furniture, Policy};
use super::*;
use std::ops::Range;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct CatalogV1 {
    source: String,
    pub pages: Vec<Page>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Page {
    pub number: u32,
    pub eligibility_loss: Option<eligibility::Omission>,
    pub furniture_only: bool,
    pub spans: Vec<Span>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Span {
    pub block_id: String,
    pub bytes: Range<usize>,
    pub content: Content,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Content {
    Exact(String),
    Furniture,
    Incomplete,
    Oversize,
}

impl CatalogV1 {
    pub(super) fn build(
        doc: &NormalizedDocument,
        chunks: &ChunkedDocument,
    ) -> Result<Self, PipelineFailure> {
        validate_chunked_document(chunks)?;
        validate_normalized_chunk_boundary(doc, chunks)?;
        let furniture = Furniture::for_policy(doc, Policy::ListV1);
        let mut catalog = Self {
            source: pages::fingerprint(doc)?,
            pages: Vec::with_capacity(doc.pages.len()),
        };
        let mut context = Context::default();
        for (index, page) in doc.pages.iter().enumerate() {
            let text = page
                .content
                .iter()
                .map(|b| b.text.as_str())
                .collect::<Vec<_>>()
                .join("\n\n");
            let eligibility_loss = eligibility::classify(&text);
            catalog.pages.push(Page {
                number: page.page_number,
                eligibility_loss,
                furniture_only: furniture.excluded_pages.contains(&page.page_number),
                spans: Vec::new(),
            });
            if eligibility_loss.is_some() {
                continue;
            }
            for block in &page.content {
                let mut cursor = 0;
                for &(start, end) in furniture.retained_ranges(&block.block_id) {
                    record_gap(&mut catalog.pages[index].spans, block, cursor..start);
                    for (position, (range, complete)) in
                        quote_segments::list_units(&block.text[start..end]).enumerate()
                    {
                        let bytes = start + range.start..start + range.end;
                        context.append(&mut catalog.pages, block, bytes, complete, position == 0);
                    }
                    cursor = end;
                }
                record_gap(
                    &mut catalog.pages[index].spans,
                    block,
                    cursor..block.text.len(),
                );
            }
        }
        Ok(catalog)
    }

    /// Reconstruct everything, including exclusions and identical occurrences,
    /// instead of accepting any substring match in the cited block.
    pub(super) fn validate(
        &self,
        doc: &NormalizedDocument,
        chunks: &ChunkedDocument,
    ) -> Result<(), PipelineFailure> {
        if *self != Self::build(doc, chunks)? {
            return Err(stage_failure(
                PipelineStage::Analyze,
                "INVALID_LIST_CATALOG",
                "The list catalog differs from its normalized source",
                false,
            ));
        }
        Ok(())
    }
}

// Within a retained range the segmenter joins governing clauses. At a
// discontinuity we cannot quote across the gap. Withhold both sides instead.
#[derive(Default)]
struct Context<'a> {
    previous: Option<(usize, usize)>,
    open: Option<&'a str>,
}

impl<'a> Context<'a> {
    fn append(
        &mut self,
        pages: &mut [Page],
        block: &'a NormalizedBlock,
        bytes: Range<usize>,
        complete: bool,
        starts_range: bool,
    ) {
        let text = &block.text[bytes.clone()];
        let detached = quote_segments::qualification(text);
        if detached {
            if let Some((page, index)) = self.previous {
                pages[page].spans[index].content = Content::Incomplete;
            }
        }
        let content = if !complete
            || (starts_range
                && self
                    .open
                    .is_some_and(|previous| quote_segments::continues(previous, text)))
            || detached
        {
            Content::Incomplete
        } else if text.chars().count() > MAX_CLAIM_CHARACTERS {
            Content::Oversize
        } else {
            Content::Exact(text.to_owned())
        };
        self.open = (!complete).then_some(text);
        let page = pages.len() - 1;
        self.previous = Some((page, pages[page].spans.len()));
        pages[page].spans.push(Span {
            block_id: block.block_id.clone(),
            bytes,
            content,
        });
    }
}

fn record_gap(spans: &mut Vec<Span>, block: &NormalizedBlock, bytes: Range<usize>) {
    if !bytes.is_empty() {
        spans.push(Span {
            block_id: block.block_id.clone(),
            bytes,
            content: Content::Furniture,
        });
    }
}

mod tests;
