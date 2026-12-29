//! Inactive General list catalog and selection. No delivery or saved-format changes.
mod classification;
use super::coherent::page_furniture::{Furniture, Policy};
use super::*;
use std::ops::Range;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct CatalogV1 {
    source: String,
    pub pages: Vec<Page>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Page {
    pub number: u32,
    pub eligibility_loss: Option<eligibility::Omission>,
    pub furniture_only: bool,
    pub heading_eligible: bool,
    pub spans: Vec<Span>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Span {
    pub block_id: String,
    pub bytes: Range<usize>,
    pub content: Content,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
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
        let mut boundaries = quote_segments::ListBoundaries::new(doc);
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
                heading_eligible: eligibility::heading_admitted(&text),
                furniture_only: furniture.excluded_pages.contains(&page.page_number),
                spans: Vec::new(),
            });
            if eligibility_loss.is_some() {
                continue;
            }
            for block in &page.content {
                let mut cursor = 0;
                let ranges = furniture.retained_ranges(&block.block_id);
                for (position, &(start, end)) in ranges.iter().enumerate() {
                    record_gap(&mut catalog.pages[index].spans, block, cursor..start);
                    let more_in_block = position + 1 < ranges.len();
                    for (bytes, complete) in
                        boundaries.units(block, start..end, page.page_number, more_in_block)
                    {
                        context.append(&mut catalog.pages, block, bytes, complete);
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
struct Context {
    previous: Option<(usize, usize)>,
}

impl Context {
    fn append(
        &mut self,
        pages: &mut [Page],
        block: &NormalizedBlock,
        bytes: Range<usize>,
        complete: bool,
    ) {
        let text = &block.text[bytes.clone()];
        let detached = quote_segments::qualification(text);
        if detached {
            if let Some((page, index)) = self.previous {
                pages[page].spans[index].content = Content::Incomplete;
            }
        }
        let content = if !complete || detached {
            Content::Incomplete
        } else if text.chars().count() > MAX_CLAIM_CHARACTERS {
            Content::Oversize
        } else {
            Content::Exact(text.to_owned())
        };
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
