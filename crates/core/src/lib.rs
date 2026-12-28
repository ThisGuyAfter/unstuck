//! Deterministic, offline task planner. No dependencies.

pub mod rooms;
pub mod state;
mod templates;
use templates::{Template, TEMPLATES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    Lots,
    Some,
    Little,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub text: String,
    pub minutes: u32,
}

#[derive(Debug)]
pub struct Plan {
    pub kind: &'static str,
    pub steps: Vec<Step>,
}

impl Plan {
    pub fn total_minutes(&self) -> u32 {
        self.steps.iter().map(|s| s.minutes).sum()
    }
}

fn matches(t: &Template, text: &str) -> bool {
    t.matches.iter().any(|fragments| {
        let mut rest = text;
        fragments.iter().all(|f| match rest.find(f) {
            Option::Some(i) => {
                rest = &rest[i + f.len()..];
                true
            }
            None => false,
        })
    })
}

fn step(text: impl Into<String>, minutes: u32) -> Step {
    Step { text: text.into(), minutes }
}

fn generic(task: &str) -> Vec<Step> {
    let mut clean = task.trim();
    if clean.to_ascii_lowercase().starts_with("please ") {
        clean = clean[7..].trim_start();
    }
    for p in ["i need to ", "i have to ", "i want to ", "need to ", "have to ", "want to "] {
        if clean.get(..p.len()).is_some_and(|s| s.eq_ignore_ascii_case(p)) {
            clean = &clean[p.len()..];
            break;
        }
    }
    let mut chars = clean.chars();
    let action: String = chars.next().into_iter().flat_map(char::to_lowercase).chain(chars).collect();
    vec![
        step(format!("Get the specific item or place for “{clean}” in front of you."), 3),
        step(format!("Decide what “{clean}” means when it is finished. Write down one visible result."), 3),
        step(format!("Do the first small action toward {action}."), 5),
        step("Finish that small part and check what remains.", 3),
        step("Choose the next action, or leave yourself a clear note for later.", 2),
    ]
}

pub fn build_plan(task: &str, support: Support) -> Plan {
    let lower = task.to_lowercase();
    let template = TEMPLATES.iter().find(|t| matches(t, &lower));
    let base = match template {
        Option::Some(t) => t.steps.iter().map(|&(s, m)| step(s, m)).collect(),
        None => generic(task),
    };
    let steps = match support {
        Support::Some => base,
        Support::Lots => base
            .into_iter()
            .flat_map(|s| {
                if s.minutes < 5 {
                    return vec![s];
                }
                let minutes = ((s.minutes as f32 * 0.55).round() as u32).max(2);
                vec![step(s.text, minutes), step("Pause and check that this part is done before moving on.", 1)]
            })
            .collect(),
        Support::Little => {
            let last = base.len() - 1;
            base.into_iter()
                .enumerate()
                .filter(|(i, _)| *i == last || i % 2 == 0)
                .map(|(_, s)| step(s.text, ((s.minutes as f32 * 1.35).round() as u32).max(3)))
                .collect()
        }
    };
    Plan { kind: template.map_or("general", |t| t.name), steps }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_templates() {
        assert_eq!(build_plan("Clean out my photos", Support::Some).kind, "photos");
        assert_eq!(build_plan("tidy my work space", Support::Some).kind, "desk");
        assert_eq!(build_plan("call the dentist", Support::Some).kind, "general");
    }

    #[test]
    fn support_changes_granularity() {
        let n = |s| build_plan("do laundry", s).steps.len();
        assert!(n(Support::Lots) > n(Support::Some));
        assert!(n(Support::Little) < n(Support::Some));
    }

    #[test]
    fn generic_strips_lead_in() {
        let p = build_plan("Please I need to Call Sam", Support::Some);
        assert_eq!(p.steps[2].text, "Do the first small action toward call Sam.");
    }
}
