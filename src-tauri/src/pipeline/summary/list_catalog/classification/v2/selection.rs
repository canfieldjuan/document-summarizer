//! Initial General reservations, before page coverage or capacity decisions.
use super::*;
use std::collections::VecDeque;

impl Decision {
    fn questions(&self) -> &[Question] {
        match self {
            Self::Single(one) => one,
            Self::Pair(both) => both,
            Self::Ordinary(_) => &[],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Passage {
    id: String,
    page: u32,
    block: String,
    bytes: Range<usize>,
    quote: String,
}

impl Passage {
    // One charged item. Separators, the heading and notices belong to list fit.
    fn line(&self) -> String {
        format!("“{}” (p. {})", self.quote, self.page)
    }
}

struct Entry {
    item: Passage,
    decision: Decision,
    linked_to_previous: bool,
    reserved_for: Vec<Question>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Reservations {
    version: &'static str,
    classification: String,
    items: Vec<Passage>,
}

struct QuestionPlan {
    classification: String,
    entries: Vec<Entry>,
    basis: fit::Basis,
}

const SELECTION_VERSION: &str = "general_list_selection_v1";

impl QuestionPlan {
    // Replay checks the original receipt, complete catalog, policy and page
    // membership. Only the catalog can supply text, ranges and reading order.
    fn from_receipt(
        raw: &str,
        expected: &str,
        source: &CatalogV2,
        doc: &NormalizedDocument,
        chunks: &ChunkedDocument,
    ) -> Option<Self> {
        let saved = Classification::replay(raw, expected, source, doc, chunks)?;
        let mut entries = Vec::new();
        for (record, page) in saved.records.iter().zip(&source.pages) {
            if let Outcome::Classified(labels) = &record.outcome {
                append_page(&mut entries, page, &record.catalog, labels);
            }
        }
        reserve(&mut entries);
        Some(Self {
            basis: fit::Basis::new(doc, source, &saved),
            classification: expected.to_owned(),
            entries,
        })
    }

    fn required_items(&self) -> impl Iterator<Item = &Passage> {
        self.entries
            .iter()
            .filter(|e| !e.reserved_for.is_empty())
            .map(|e| &e.item)
    }

    fn reservations(&self) -> Reservations {
        Reservations {
            version: SELECTION_VERSION,
            classification: self.classification.clone(),
            items: self.required_items().cloned().collect(),
        }
    }

    // Admission of the initial set only. A later coverage restart can replace
    // it. Neither a citation alone nor a partial run proves an answer complete.
    fn admit_reservations(&self, proposed: &Reservations) -> Option<Reservations> {
        let required = self.reservations();
        (required == *proposed).then_some(required)
    }

    // Page representatives and other already selected IDs have spent their
    // turns. Yielding an ID retires it even if the caller refuses it for size.
    fn question_turns<'a>(&'a self, already_selected: &HashSet<&str>) -> Vec<&'a Passage> {
        let mut retired = already_selected.clone();
        let mut turns = Vec::new();
        for additional in [false, true] {
            let mut queues: VecDeque<_> = QUESTIONS
                .iter()
                .map(|(question, _)| {
                    self.entries.iter().filter(move |entry| {
                        entry.reserved_for.is_empty() == additional
                            && entry.decision.questions().contains(question)
                    })
                })
                .collect();
            while let Some(mut queue) = queues.pop_front() {
                if let Some(entry) = queue.find(|e| retired.insert(e.item.id.as_str())) {
                    turns.push(&entry.item);
                    queues.push_back(queue);
                }
            }
        }
        turns
    }
}

fn append_page(entries: &mut Vec<Entry>, page: &Page, catalog: &str, labels: &Decisions<Decision>) {
    let (candidates, _) = page_inputs(page, catalog);
    let mut scope = Scope::new(catalog, page, candidates);
    // Keep original indices. A fit loss is still a gap in Scope::linked.
    scope.targets.retain(|t| labels.contains_key(&t.id));
    for (index, target) in scope.targets.iter().enumerate() {
        let span = &page.spans[target.index];
        entries.push(Entry {
            item: Passage {
                id: target.id.clone(),
                page: page.number,
                block: span.block_id.clone(),
                bytes: span.bytes.clone(),
                quote: target.quote.to_owned(),
            },
            decision: labels[&target.id],
            linked_to_previous: scope.linked(index),
            reserved_for: Vec::new(),
        });
    }
}

fn reserve(entries: &mut [Entry]) {
    // Each question has its own run. Never remove a shared occurrence while
    // computing another question's membership.
    for &(question, _) in QUESTIONS {
        let mut previous = None;
        for (index, entry) in entries.iter_mut().enumerate() {
            if !entry.decision.questions().contains(&question) {
                continue;
            }
            if let Some(last) = previous {
                if question != Question::Parties && (index != last + 1 || !entry.linked_to_previous)
                {
                    break;
                }
            }
            entry.reserved_for.push(question);
            previous = Some(index);
        }
    }
}

mod fit;
mod tests;
