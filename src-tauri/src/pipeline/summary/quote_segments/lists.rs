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

// A noninitial ordinal or joining conjunction needs preceding context.
// A new list and ordinary standalone sentences still start normally.
pub(super) fn missing_introduction(text: &str) -> bool {
    let first = text
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(first.as_str(), "and" | "or" | "but")
        || item(text).is_some_and(|(marker, _)| marker.child_kind().is_none())
}

// A level remembers its numbering across both gaps and retained ranges.
// A printed single I, V or X may still be a letter until a sibling settles it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Bullet,
    Decimal,
    Letter,
    Roman,
    Ambiguous,
}

struct Level {
    last: Marker,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Step {
    Restart,
    Gap,
    Exact,
}

impl Marker {
    fn open(self) -> Level {
        let kind = match &self {
            Self::Bullet(_) => Kind::Bullet,
            Self::Ordinal { number, .. } => match number.as_bytes() {
                [b'0'..=b'9', ..] => Kind::Decimal,
                [b'i' | b'I' | b'v' | b'V' | b'x' | b'X'] => Kind::Ambiguous,
                [_] => Kind::Letter,
                _ => Kind::Roman,
            },
        };
        Level { last: self, kind }
    }

    fn child_kind(&self) -> Option<Kind> {
        match self {
            Self::Bullet(_) => Some(Kind::Bullet),
            Self::Ordinal { number, .. } => match number.rsplit('.').next()? {
                "1" => Some(Kind::Decimal),
                "a" | "A" => Some(Kind::Letter),
                "i" | "I" => Some(Kind::Roman),
                _ => None,
            },
        }
    }
}

impl Level {
    fn step(&self, next: &Marker, kind: Kind) -> Option<Step> {
        let (a, b) = match (&self.last, next) {
            (Marker::Bullet(a), Marker::Bullet(b)) => return (a == b).then_some(Step::Exact),
            (
                Marker::Ordinal {
                    delimiter: old,
                    number: a,
                },
                Marker::Ordinal {
                    delimiter: new,
                    number: b,
                },
            ) if old == new => (a.as_str(), b.as_str()),
            _ => return None,
        };
        let (old, new) = if kind == Kind::Decimal {
            let (parent, last) = a.rsplit_once('.').unwrap_or(("", a));
            let (other, next) = b.rsplit_once('.').unwrap_or(("", b));
            if parent != other {
                return None;
            }
            (last.parse::<u64>().ok()?, next.parse::<u64>().ok()?)
        } else {
            if !b.as_bytes()[0].is_ascii_alphabetic()
                || a.as_bytes()[0].is_ascii_uppercase() != b.as_bytes()[0].is_ascii_uppercase()
            {
                return None;
            }
            if kind == Kind::Letter {
                let [y] = b.as_bytes() else { return None };
                (u64::from(a.as_bytes()[0]), u64::from(*y))
            } else {
                let roman = |n: &str| article_ordinal(&n.to_ascii_uppercase()).map(u64::from);
                (roman(a)?, roman(b)?)
            }
        };
        Some(match new.checked_sub(old) {
            Some(1) => Step::Exact,
            Some(2..) => Step::Gap,
            _ => Step::Restart,
        })
    }

    fn successor(&self, next: &Marker) -> Option<(Step, Kind)> {
        if self.kind != Kind::Ambiguous {
            return Some((self.step(next, self.kind)?, self.kind));
        }
        let letter = self.step(next, Kind::Letter);
        let roman = self.step(next, Kind::Roman);
        let kind = match letter.cmp(&roman) {
            std::cmp::Ordering::Greater => Kind::Letter,
            std::cmp::Ordering::Less => Kind::Roman,
            std::cmp::Ordering::Equal => Kind::Ambiguous,
        };
        Some((letter.max(roman)?, kind))
    }
}

enum Introduction {
    Governing,
    Neutral,
    Other,
}

pub(super) fn governs(text: &str) -> bool {
    matches!(introduction(text), Introduction::Governing)
}

fn introduction(text: &str) -> Introduction {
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
                    | "excluded"
                    | "exclusion"
                    | "exclusions"
                    | "restriction"
                    | "restrictions"
                    | "prohibited"
                    | "limitations"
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
        return Introduction::Governing;
    }
    if matches!(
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
    ) {
        Introduction::Neutral
    } else {
        Introduction::Other
    }
}

#[derive(Default)]
pub(super) struct Sequence {
    enclosing: Option<Level>,
    levels: Vec<Level>,
    opens_child: bool,
}

impl Sequence {
    // An unnumbered introduction may start mid-list. A nested level
    // needs a first marker in a style that is not already open.
    fn advance(&mut self, marker: Marker) -> bool {
        let path = self.enclosing.iter().chain(&self.levels);
        if self.opens_child {
            if self.enclosing.is_none() && self.levels.is_empty() {
                self.levels.push(marker.open());
                return true;
            }
            if let Some(kind) = marker.child_kind() {
                // The enclosing marker can match the first child. Only a
                // list that already has an item can restart.
                let open = !self.levels.is_empty()
                    && path.clone().any(|level| {
                        let active = match level.kind {
                            Kind::Ambiguous => Kind::Roman,
                            other => other,
                        };
                        active == kind && level.step(&marker, kind).is_some()
                    });
                if !open {
                    self.levels.push(Level { last: marker, kind });
                    return true;
                }
            }
        }
        // max_by_key chooses the last tie. Walking outside in gives the
        // deepest exact successor priority, then the deepest forward gap.
        let best = path
            .enumerate()
            .filter_map(|(depth, level)| Some((depth, level.successor(&marker)?)))
            .max_by_key(|(_, (step, _))| *step);
        let Some((depth, (Step::Exact | Step::Gap, kind))) = best else {
            return false;
        };
        let Some(index) = depth.checked_sub(usize::from(self.enclosing.is_some())) else {
            return false; // The enclosing clause resumes outside this unit.
        };
        self.levels.truncate(index);
        self.levels.push(Level { last: marker, kind });
        true
    }

    pub(super) fn resume(
        &mut self,
        opening: &str,
        unfinished: bool,
        starts_with_field: bool,
    ) -> bool {
        match item(opening) {
            Some((marker, _)) => self.advance(marker),
            // A bare governing label ("Exclusions:") can look like a freestanding
            // form label at a page edge. It still owns its first unmarked field.
            None => {
                (unfinished || starts_with_field && self.levels.is_empty())
                    && after_marker(opening).is_none()
            }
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
    let opening = item(intro);
    let mut needs_body = opening.as_ref().is_some_and(|(_, body)| body.is_empty());
    let mut governing_heading = false;
    let mut sequence = if let Some(sequence) = prior {
        sequence
    } else {
        if first.complete || needs_body {
            return Run::default();
        }
        match introduction(intro) {
            Introduction::Governing => {
                // Only a heading can stand alone across a break without
                // a colon or items. A condition in a form is not a heading.
                governing_heading =
                    eligibility::heading_title(intro, 1) || intro.chars().all(char::is_alphabetic);
            }
            Introduction::Neutral => {
                return Run {
                    finished: true,
                    ..Run::default()
                }
            }
            Introduction::Other if lone_label(intro) || eligibility::heading_title(intro, 1) => {
                return Run::default();
            }
            Introduction::Other => {}
        }
        Sequence {
            enclosing: opening.map(|(marker, _)| marker.open()),
            ..Sequence::default()
        }
    };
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
    let open = !sequence.levels.is_empty() || governing_heading || intro.ends_with(':');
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
        .flat_map(|group| super::list_prose(source, group, false, false));
    let mut marker = parts.next().unwrap();
    assert_eq!(&source[marker.start..marker.end], "1.");
    assert!(!marker.complete);
    let rest = parts.collect::<Vec<_>>();
    let run = bind(source, &mut marker, &rest, None);
    assert_eq!(run.consumed, 0);
    assert_eq!(marker.end, "1.".len());
}

#[test]
fn a_phone_area_code_is_not_a_list_ordinal() {
    assert!(item("(555) 555-0100").is_none());
    assert!(item("(555) Payment is due.").is_some());
}
