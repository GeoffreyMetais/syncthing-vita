use std::collections::{HashMap, HashSet};

use syncthing_core::DeviceId;

use super::timing::{MAX_REPORTS_PER_SUBJECT, MAX_UNKNOWN_DEVICE_REPORTS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownReport {
    First,
    Quiet,
    LimitReached,
}

#[derive(Debug, Default)]
pub struct ReportMemory {
    by_subject: HashMap<String, HashSet<String>>,
    unknown: HashSet<(&'static str, DeviceId)>,
    unknown_limit_reported: bool,
}

impl ReportMemory {
    pub fn first(&mut self, subject: &str, detail: &str) -> bool {
        let details = self.by_subject.entry(subject.to_owned()).or_default();
        if details.contains(detail) || details.len() >= MAX_REPORTS_PER_SUBJECT {
            return false;
        }
        details.insert(detail.to_owned());
        true
    }

    pub fn unknown_device(&mut self, channel: &'static str, id: DeviceId) -> UnknownReport {
        if self.unknown.contains(&(channel, id)) {
            return UnknownReport::Quiet;
        }
        if self.unknown.len() < MAX_UNKNOWN_DEVICE_REPORTS {
            self.unknown.insert((channel, id));
            return UnknownReport::First;
        }
        if self.unknown_limit_reported {
            UnknownReport::Quiet
        } else {
            self.unknown_limit_reported = true;
            UnknownReport::LimitReached
        }
    }

    pub fn len(&self) -> usize {
        self.by_subject.len()
            + self.by_subject.values().map(HashSet::len).sum::<usize>()
            + self.unknown.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
