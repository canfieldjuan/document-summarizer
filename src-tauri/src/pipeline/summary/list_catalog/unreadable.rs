//! Source evidence for the inactive catalog, before any classifier decisions.
use super::*;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(super) enum Availability {
    Readable,
    NoReadableText,
}

impl Availability {
    pub(super) fn is_readable(&self) -> bool {
        *self == Self::Readable
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct TechnicalLosses {
    unreadable: BTreeSet<u32>,
    unassessed: BTreeSet<u32>,
}

impl TechnicalLosses {
    pub(super) fn from_pages(pages: &[Page]) -> Self {
        let mut losses = Self::default();
        for page in pages {
            match page.availability {
                Availability::NoReadableText => {
                    losses.unreadable.insert(page.number);
                }
                Availability::Readable => {
                    if page
                        .spans
                        .iter()
                        .any(|span| matches!(span.content, Content::Incomplete | Content::Oversize))
                    {
                        losses.unassessed.insert(page.number);
                    }
                }
            }
        }
        losses
    }

    pub(super) fn unassessed(&mut self, page: u32) {
        self.unassessed.insert(page);
    }

    pub(super) fn line(&self) -> Option<String> {
        let mut sentences = Vec::new();
        for (message, pages) in [
            ("No readable text", &self.unreadable),
            ("Some text could not be assessed", &self.unassessed),
        ] {
            if !pages.is_empty() {
                sentences.push(page_message(message, pages));
            }
        }
        (!sentences.is_empty()).then(|| sentences.join(" "))
    }
}

pub(super) fn page_message(message: &str, pages: &BTreeSet<u32>) -> String {
    let label = if pages.len() == 1 { "p." } else { "pp." };
    let numbers = pages
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    format!("{message} ({label} {numbers}).")
}

// A known answer or party is counted once, even when several pages support it.
// Empty locations say nothing about whether another fact exists.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Requirement {
    Unknown,
    Required,
    TechnicallyUnavailable(BTreeSet<u32>),
}

// Bind candidate positions and disclosure to the reconstructed V2 catalog.
// The existing test-only classifier remains bound to CatalogV1.
pub(super) struct SourceEvidence<'a> {
    pages: &'a [Page],
    losses: TechnicalLosses,
}

impl CatalogV2 {
    pub(super) fn evidence<'a>(
        &'a self,
        doc: &NormalizedDocument,
        chunks: &ChunkedDocument,
    ) -> Result<SourceEvidence<'a>, PipelineFailure> {
        self.validate(doc, chunks)?;
        Ok(SourceEvidence {
            pages: &self.pages,
            losses: TechnicalLosses::from_pages(&self.pages),
        })
    }
}

impl SourceEvidence<'_> {
    pub(super) fn pages(&self) -> &[Page] {
        self.pages
    }

    // Keep the original page and span positions. Filtering before numbering
    // would change IDs on pages with a technical loss or furniture.
    pub(super) fn candidates(&self) -> impl Iterator<Item = (u32, usize, &Span)> {
        self.pages.iter().flat_map(|page| {
            page.spans
                .iter()
                .enumerate()
                .filter_map(move |(index, span)| {
                    matches!(span.content, Content::Exact(_)).then_some((page.number, index, span))
                })
        })
    }

    pub(super) fn requirement(
        &self,
        known_pages: &BTreeSet<u32>,
    ) -> Result<Requirement, PipelineFailure> {
        if known_pages.is_empty() {
            return Ok(Requirement::Unknown);
        }
        // Normalization guarantees contiguous, one-based page numbers.
        if known_pages
            .iter()
            .any(|&n| n == 0 || n as usize > self.pages.len())
        {
            return Err(stage_failure(
                PipelineStage::Analyze,
                "INVALID_LIST_EVIDENCE_PAGE",
                "The supplied evidence refers to a page outside the document",
                false,
            ));
        }
        if known_pages.is_subset(&self.losses.unreadable) {
            return Ok(Requirement::TechnicallyUnavailable(known_pages.clone()));
        }
        // Losing readable text to segmentation or a later stage never
        // removes an item from the inventory of required answers.
        Ok(Requirement::Required)
    }

    pub(super) fn technical_line(&self) -> Option<String> {
        self.losses.line()
    }

    pub(super) fn verify_line(&self, line: Option<&str>) -> Result<(), PipelineFailure> {
        if self.technical_line().as_deref() != line {
            return Err(stage_failure(
                PipelineStage::Analyze,
                "INVALID_LIST_DISCLOSURE",
                "The technical notice differs from the catalog evidence",
                false,
            ));
        }
        Ok(())
    }
}
