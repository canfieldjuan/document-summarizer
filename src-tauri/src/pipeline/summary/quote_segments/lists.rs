//! Ordered item boundaries for the offline General catalog. Only the marker
//! path can outlive a retained range, never a quote or an offset.
use super::super::{coherent::whole_clauses::article_ordinal, eligibility, MAX_CLAIM_CHARACTERS};
use super::{after_marker, lone_label, ordinal_marker, Unit};

pub(super) enum Marker {
    Bullet(char),
    Ordinal { delimiter: char, number: String },
}

pub(super) fn item(text: &str) -> Option<(Marker, &str)> {
    let (token, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    if matches!(token, "-" | "–" | "—" | "•" | "*") {
        return Some((Marker::Bullet(token.chars().next()?), rest.trim_start()));
    }
    let (body, _, marker) = ordinal_marker(text, None)?;
    // A parenthesized area code may start a wrapped phone value.
    let row = text.lines().next().unwrap_or_default().trim_end();
    (!eligibility::contact_value(row)).then_some((marker?, body))
}

impl Marker {
    // A single Roman letter may also be an alphabetic ordinal (h, i, j).
    fn follows(&self, prior: &Self) -> bool {
        let (a, b) = match (prior, self) {
            (Self::Bullet(a), Self::Bullet(b)) => return a == b,
            (
                Self::Ordinal {
                    delimiter: old,
                    number: a,
                },
                Self::Ordinal {
                    delimiter: new,
                    number: b,
                },
            ) if old == new => (a.as_str(), b.as_str()),
            _ => return false,
        };
        if a.starts_with(|c: char| c.is_ascii_digit()) {
            let (parent, last) = a.rsplit_once('.').unwrap_or(("", a));
            let (other, next) = b.rsplit_once('.').unwrap_or(("", b));
            return parent == other
                && last
                    .parse::<u64>()
                    .ok()
                    .and_then(|n| n.checked_add(1))
                    .is_some_and(|n| next.parse::<u64>() == Ok(n));
        }
        if !b.as_bytes()[0].is_ascii_alphabetic()
            || a.as_bytes()[0].is_ascii_uppercase() != b.as_bytes()[0].is_ascii_uppercase()
        {
            return false;
        }
        matches!((a.as_bytes(), b.as_bytes()), ([x], [y]) if *x + 1 == *y)
            || article_ordinal(&a.to_ascii_uppercase())
                .is_some_and(|n| article_ordinal(&b.to_ascii_uppercase()) == Some(n + 1))
    }
}

fn neutral(text: &str) -> bool {
    let text = text.trim_end_matches([':', '-', '–', '—']).trim_end();
    let lower = text.to_lowercase();
    let words: Vec<_> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    if lower.contains("n't")
        || lower.contains("n’t")
        || words.iter().any(|word| {
            matches!(
                *word,
                "no" | "not"
                    | "never"
                    | "cannot"
                    | "except"
                    | "excluding"
                    | "exclude"
                    | "excludes"
                    | "unless"
                    | "if"
                    | "provided"
                    | "conditional"
                    | "without"
                    | "only"
            )
        })
        || words.windows(2).any(|w| w == ["subject", "to"])
    {
        return false;
    }
    matches!(
        words.as_slice(),
        [.., "agree" | "agrees", "as", "follows"]
            | [.., "agree" | "agrees", "to", "the", "following"]
            | [.., "agree" | "agrees", "to", "the", "following", "terms"]
            | [.., "the", "following", "terms", "apply"]
            | [
                ..,
                "the",
                "following",
                "terms",
                "and",
                "conditions",
                "apply"
            ]
            | ["terms"]
            | ["terms", "and", "conditions"]
            | ["general" | "payment", "terms"]
    )
}

#[derive(Default)]
pub(super) struct Sequence {
    levels: Vec<Marker>,
    opens_child: bool,
}

impl Sequence {
    // Only an introducing clause may start a child. Otherwise a matching
    // enclosing sequence pops all its children. A restart ends this list.
    fn advance(&mut self, marker: Marker) -> bool {
        if let Some(depth) = self.levels.iter().rposition(|last| marker.follows(last)) {
            self.levels.truncate(depth);
        } else if !self.opens_child {
            return false;
        }
        self.levels.push(marker);
        true
    }

    pub(super) fn resume(&mut self, opening: &str, unfinished: bool) -> bool {
        match item(opening) {
            Some((marker, _)) => self.advance(marker),
            None => unfinished && after_marker(opening).is_none(),
        }
    }
}

#[derive(Default)]
pub(super) struct Run {
    pub consumed: usize,
    pub finished: bool,
    pub carry: Option<Sequence>,
}

// Commit intervening prose only once the next item proves continuity.
// A heading or unrelated ordinal ends the scan even if a later number fits.
pub(super) fn bind(source: &str, first: &mut Unit, rest: &[Unit], prior: Option<Sequence>) -> Run {
    let text = |u: &Unit| &source[u.start..u.end];
    let intro = text(first);
    let mut needs_body = item(intro).is_some_and(|(_, body)| body.is_empty());
    if prior.is_none() {
        if first.complete || needs_body {
            return Run::default();
        }
        if neutral(intro) {
            // Keep the opener recorded without making the next page depend on it.
            return Run {
                finished: true,
                ..Run::default()
            };
        }
        if eligibility::heading_title(intro, 1) {
            return Run::default();
        }
    }
    let mut sequence = prior.unwrap_or_default();
    sequence.opens_child = !first.complete && !needs_body;
    let mut consumed = 0;
    for (index, part) in rest.iter().enumerate() {
        let row = text(part);
        if let Some((marker, body)) = item(row) {
            if !sequence.advance(marker) {
                break;
            }
            needs_body = body.is_empty();
        } else if after_marker(row).is_some() {
            break;
        } else if needs_body {
            needs_body = false;
        } else if sequence.levels.is_empty() {
            break;
        } else {
            continue;
        }
        consumed = index + 1;
        sequence.opens_child = !part.complete && !needs_body;
    }
    let last = rest[..consumed].last().unwrap_or(first);
    let end = last.end;
    let finished = last.complete;
    let open = !sequence.levels.is_empty() || intro.ends_with(':') && !lone_label(intro);
    first.complete = finished && source[first.start..end].chars().count() <= MAX_CLAIM_CHARACTERS;
    first.end = end;
    Run {
        consumed,
        finished,
        carry: open.then_some(sequence),
    }
}

#[test]
fn a_marker_on_its_own_is_a_prefix_for_the_heading_parser() {
    let source = "1.\n\nDelivery Terms. Service begins tomorrow.";
    let mut parts = super::groups(source, MAX_CLAIM_CHARACTERS)
        .into_iter()
        .flat_map(|group| super::list_prose(source, group, false));
    let mut marker = parts.next().unwrap();
    assert_eq!(&source[marker.start..marker.end], "1.");
    assert!(!marker.complete);
    let rest = parts.collect::<Vec<_>>();
    let run = bind(source, &mut marker, &rest, None);
    assert_eq!(run.consumed, 0);
    assert_eq!(marker.end, "1.".len());
}
