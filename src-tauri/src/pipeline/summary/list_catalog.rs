//! Inactive General list catalog and selection. No delivery or saved-format changes.
mod classification;
use super::coherent::page_furniture::{Furniture, Policy};
use super::*;
use std::ops::Range;

// Keep the old classifier statically bound to its original segmentation.
pub(super) type CatalogV1 = Catalog<false>;
pub(super) type CatalogV2 = Catalog<true>;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Catalog<const PRINTED_ROWS: bool> {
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

impl CatalogV2 {
    fn page_identity(&self, index: usize) -> Result<String, PipelineFailure> {
        pages::fingerprint(&("general_list_catalog_v2", &self.source, &self.pages[index]))
    }
}

impl<const PRINTED_ROWS: bool> Catalog<PRINTED_ROWS> {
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
                    for unit in boundaries.units::<PRINTED_ROWS>(
                        block,
                        start..end,
                        page.page_number,
                        more_in_block,
                    ) {
                        context.append(&mut catalog.pages, block, unit);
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
    previous_field: bool,
}

impl Context {
    fn append(
        &mut self,
        pages: &mut [Page],
        block: &NormalizedBlock,
        unit: quote_segments::ListUnit,
    ) {
        let quote_segments::ListUnit {
            bytes,
            complete,
            printed_field,
        } = unit;
        let text = &block.text[bytes.clone()];
        let detached = quote_segments::qualification(text)
            || self.previous_field && quote_segments::continues_field(text);
        self.previous_field = printed_field;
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
