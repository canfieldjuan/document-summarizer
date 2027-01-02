//! Offline fit of replayed General decisions. No model or delivery calls.
use super::*;
use std::collections::BTreeSet;

const HEADER: &str = "Source-checked passages\nOther parts of the document may change these terms.";

pub(super) struct Basis {
    source: usize,
    native: usize,
    adjusted: usize,
    technical: Option<String>,
}

impl Basis {
    pub(super) fn new(
        doc: &NormalizedDocument,
        source: &CatalogV2,
        saved: &Classification,
    ) -> Self {
        let mut native = native_text_pages(doc);
        let mut losses = TechnicalLosses::from_pages(&source.pages);
        for (page, record) in source.pages.iter().zip(&saved.records) {
            if page.furniture_only {
                native.remove(&page.number);
            }
            if matches!(record.outcome, Outcome::TechnicalOmission(_))
                || record.excluded.iter().any(|x| x.reason == Loss::CannotFit)
            {
                losses.unassessed(page.number);
            }
        }
        // Whole-page eligibility exclusions have no admissible occurrences.
        // Headings, technical failures and model choices cannot lower this floor.
        let adjusted = source
            .pages
            .iter()
            .filter(|p| native.contains(&p.number) && p.eligibility_loss.is_none())
            .count();
        Self {
            source: source.source_chars,
            native: native.len(),
            adjusted,
            technical: losses.line(),
        }
    }

    fn covers(&self, cited: usize) -> bool {
        delivery_page_floors(self.native, self.adjusted, cited)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Tier {
    MustSee,
    Important,
    Supporting,
}

impl Entry {
    fn tier(&self) -> Option<Tier> {
        match self.decision {
            Decision::Ordinary([Verdict::NotNeeded]) => None,
            Decision::Ordinary([Verdict::Secondary]) => Some(Tier::Supporting),
            Decision::Ordinary(_) => Some(Tier::Important),
            Decision::Single(_) | Decision::Pair(_) => Some(Tier::MustSee),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
enum Limit {
    Items,
    Bytes,
    Length,
}

#[derive(Clone, Copy, Debug, Serialize)]
struct Measure {
    source: usize,
    characters: usize,
    bytes: usize,
    shared_bytes: usize,
    items: usize,
    cited: usize,
}

impl Measure {
    fn ratio(self) -> Option<f64> {
        (self.source != 0).then(|| self.characters as f64 / self.source as f64)
    }

    fn limit(self) -> Option<Limit> {
        if self.items > direct::MAX_CLAIMS {
            Some(Limit::Items)
        } else if self.bytes.saturating_add(self.shared_bytes) > MAX_DELIVERY_SUMMARY_TEXT_BYTES {
            Some(Limit::Bytes)
        } else if self.characters > (self.source / 3).max(1500) {
            Some(Limit::Length)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
enum Pass {
    Priority,
    Shortest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
enum FailureReason {
    EmptySource,
    Coverage,
    Size(Limit),
}

#[derive(Debug, Serialize)]
struct Attempt<'a> {
    pass: Pass,
    start: Vec<&'a str>,
    representatives: Vec<&'a str>,
    measure: Measure,
    failure: Option<FailureReason>,
}

#[derive(Default, Debug)]
struct Group<'a> {
    items: Vec<&'a Passage>,
    pages: BTreeSet<u32>,
}

#[derive(Debug)]
struct List<'a> {
    text: String,
    measure: Measure,
    selected: Vec<&'a Passage>,
    omitted: [Group<'a>; 3],
}

impl<'a> List<'a> {
    fn warning(&self) -> Option<&Group<'a>> {
        let group = &self.omitted[Tier::MustSee as usize];
        (!group.items.is_empty()).then_some(group)
    }
}

struct Fit<'a> {
    plan: &'a QuestionPlan,
    attempts: Vec<Attempt<'a>>,
    reference_fit: bool,
    turns: Vec<(&'a str, Option<Limit>)>,
    list: Option<List<'a>>,
}

type Ids<'a> = HashSet<&'a str>;

impl QuestionPlan {
    // Use one rendering for the pass, each trial and the final result.
    fn render(&self, ids: &Ids<'_>, shared_bytes: usize) -> List<'_> {
        let mut text = String::from(HEADER);
        let mut selected = Vec::new();
        let mut cited = HashSet::new();
        let mut omitted: [Group; 3] = Default::default();
        for entry in &self.entries {
            let Some(tier) = entry.tier() else { continue };
            let item = &entry.item;
            if ids.contains(item.id.as_str()) {
                text.push('\n');
                text.push_str(&item.line());
                selected.push(item);
                cited.insert(item.page);
            } else {
                let group = &mut omitted[tier as usize];
                group.items.push(item);
                group.pages.insert(item.page);
            }
        }
        let mut notices = Vec::new();
        for (name, group) in ["must-see", "important", "supporting"]
            .into_iter()
            .zip(&omitted)
        {
            let n = group.items.len();
            if n > 0 {
                let word = if n == 1 { "passage" } else { "passages" };
                notices.push(unreadable::page_message(
                    &format!("{n} {name} {word} left out for space"),
                    &group.pages,
                ));
            }
        }
        if notices.is_empty() {
            notices.push("Nothing was left out for space.".to_owned());
        }
        for line in notices.iter().chain(&self.basis.technical) {
            text.push('\n');
            text.push_str(line);
        }
        let measure = Measure {
            source: self.basis.source,
            characters: text.chars().count(),
            bytes: text.len(),
            shared_bytes,
            items: selected.len(),
            cited: cited.len(),
        };
        List {
            text,
            measure,
            selected,
            omitted,
        }
    }

    fn ordinary_turns<'a>(&'a self, selected: &Ids<'_>) -> Vec<&'a Passage> {
        let mut turns = Vec::new();
        let mut queues: VecDeque<_> = LABELS
            .iter()
            .map(|&label| {
                self.entries.iter().filter(move |e| {
                    e.tier() == Some(Tier::Important)
                        && e.decision == Decision::Ordinary([label])
                        && !selected.contains(e.item.id.as_str())
                })
            })
            .collect();
        while let Some(mut queue) = queues.pop_front() {
            if let Some(e) = queue.next() {
                turns.push(&e.item);
                queues.push_back(queue);
            }
        }
        turns
    }

    fn fit(&self, shared_bytes: usize) -> Fit<'_> {
        let mut fit = Fit {
            plan: self,
            attempts: Vec::new(),
            reference_fit: false,
            turns: Vec::new(),
            list: None,
        };
        let reserved = self
            .required_items()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>();
        for (reference, start) in [(true, reserved.as_slice()), (false, &[][..])] {
            for pass in [Pass::Priority, Pass::Shortest] {
                let (attempt, ids, list) = self.coverage(start, pass, shared_bytes);
                let success = attempt.failure.is_none();
                fit.attempts.push(attempt);
                if success {
                    fit.reference_fit = reference;
                    fit.list = Some(fit.allocate(ids, list));
                    return fit;
                }
            }
        }
        fit
    }

    fn coverage<'a>(
        &'a self,
        start: &[&'a str],
        pass: Pass,
        shared_bytes: usize,
    ) -> (Attempt<'a>, Ids<'a>, List<'a>) {
        let mut ids: Ids = start.iter().copied().collect();
        let mut pages: HashSet<_> = self
            .entries
            .iter()
            .filter(|e| ids.contains(e.item.id.as_str()))
            .map(|e| e.item.page)
            .collect();
        let mut candidates: Vec<_> = self
            .entries
            .iter()
            .filter_map(|e| {
                let tier = e.tier()?;
                let priority = (pass == Pass::Priority).then_some(tier);
                Some((priority, e.item.line().chars().count(), &e.item))
            })
            .collect();
        // Stable sorting leaves source order as the last tie break. The first
        // occurrence on each new page is exactly its representative.
        candidates.sort_by_key(|&(priority, length, _)| (priority, length));
        let mut representatives = Vec::new();
        for (_, _, item) in candidates {
            if self.basis.covers(pages.len()) {
                break;
            }
            if pages.insert(item.page) {
                ids.insert(item.id.as_str());
                representatives.push(item.id.as_str());
            }
        }
        let list = self.render(&ids, shared_bytes);
        let measure = list.measure;
        let failure = if measure.source == 0 {
            Some(FailureReason::EmptySource)
        } else if !self.basis.covers(measure.cited) {
            Some(FailureReason::Coverage)
        } else {
            measure.limit().map(FailureReason::Size)
        };
        (
            Attempt {
                pass,
                start: start.to_vec(),
                representatives,
                measure,
                failure,
            },
            ids,
            list,
        )
    }
}

impl<'a> Fit<'a> {
    fn allocate(&mut self, mut ids: Ids<'a>, mut list: List<'a>) -> List<'a> {
        let plan = self.plan;
        let critical = plan
            .question_turns(&ids)
            .into_iter()
            .chain(plan.ordinary_turns(&ids));
        let mut try_item = |item: &'a Passage, list: &mut List<'a>| {
            let id = item.id.as_str();
            ids.insert(id);
            let trial = plan.render(&ids, list.measure.shared_bytes);
            let limit = trial.measure.limit();
            self.turns.push((id, limit));
            match limit {
                None => *list = trial,
                Some(Limit::Length) => {
                    ids.remove(id);
                }
                Some(Limit::Items | Limit::Bytes) => return false,
            }
            true
        };
        for item in critical {
            if !try_item(item, &mut list) {
                return list;
            }
        }
        if list.warning().is_some() || !list.omitted[Tier::Important as usize].items.is_empty() {
            return list;
        }

        // Retention guides ordering only. A raw analysis target above capacity
        // cannot make a list that passed both delivery floors undeliverable.
        let goal = direct::retention_target(plan.basis.native).unwrap_or(direct::MAX_CLAIMS);
        let mut represented: HashSet<_> = list.selected.iter().map(|p| p.page).collect();
        let mut rest = Vec::new();
        let supporting = list.omitted[Tier::Supporting as usize].items.clone();
        for item in supporting {
            if represented.len() < goal && !represented.contains(&item.page) {
                if !try_item(item, &mut list) {
                    return list;
                }
                if list.measure.cited > represented.len() {
                    represented.insert(item.page);
                }
            } else {
                rest.push(item);
            }
        }
        for item in rest {
            if !try_item(item, &mut list) {
                break;
            }
        }
        list
    }

    // Every untried ranked omission on a delivered list inherits the stopping
    // limit. With only length misses, higher tier losses defer all supporting IDs.
    fn reasons(&self) -> BTreeMap<&'a str, Limit> {
        let mut reasons = BTreeMap::new();
        let mut stopping = None;
        for &(id, limit) in &self.turns {
            if let Some(reason) = limit {
                reasons.insert(id, reason);
                stopping = Some(reason);
            }
        }
        if let (Some(list), Some(reason)) = (&self.list, stopping) {
            for item in list.omitted.iter().flat_map(|g| &g.items) {
                reasons.entry(item.id.as_str()).or_insert(reason);
            }
        }
        reasons
    }
}

mod delivery;
mod tests;
