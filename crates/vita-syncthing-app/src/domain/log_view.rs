use crate::domain::defaults::LOG_HISTORY_MAX_LINES;

pub const LOG_VIEW_ROWS: usize = 19;
pub const LOG_VIEW_PAGE: usize = LOG_VIEW_ROWS - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogScope {
    Session,
    History,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogView {
    pub scope: LogScope,
    pub history: Vec<String>,
    pub from_end: usize,
}

impl Default for LogView {
    fn default() -> Self {
        Self::new()
    }
}

impl LogView {
    pub fn new() -> Self {
        Self {
            scope: LogScope::Session,
            history: Vec::new(),
            from_end: 0,
        }
    }

    pub fn lines<'a>(&'a self, session: &'a [String]) -> &'a [String] {
        match self.scope {
            LogScope::Session => session,
            LogScope::History => &self.history,
        }
    }

    pub fn window(&self, total: usize) -> (usize, usize) {
        let end = total - self.from_end.min(Self::max_from_end(total));
        (end.saturating_sub(LOG_VIEW_ROWS), end)
    }

    pub fn scroll_older(&mut self, n: usize, total: usize) {
        self.from_end =
            (self.from_end.min(Self::max_from_end(total)) + n).min(Self::max_from_end(total));
    }

    pub fn scroll_newer(&mut self, n: usize, total: usize) {
        self.from_end = self
            .from_end
            .min(Self::max_from_end(total))
            .saturating_sub(n);
    }

    pub fn show_history(&mut self, mut lines: Vec<String>) {
        if lines.len() > LOG_HISTORY_MAX_LINES {
            lines.drain(..lines.len() - LOG_HISTORY_MAX_LINES);
        }
        self.history = lines.iter().map(|l| sanitize_log_line(l)).collect();
        self.scope = LogScope::History;
        self.from_end = 0;
    }

    pub fn show_session(&mut self) {
        self.history = Vec::new();
        self.scope = LogScope::Session;
        self.from_end = 0;
    }

    pub fn on_line_logged(&mut self, line: &str) {
        if self.scope == LogScope::History {
            self.history.push(line.to_owned());
            if self.history.len() > LOG_HISTORY_MAX_LINES {
                self.history.remove(0);
            }
        }
        if self.from_end > 0 {
            self.from_end += 1;
        }
    }

    fn max_from_end(total: usize) -> usize {
        total.saturating_sub(LOG_VIEW_ROWS)
    }
}

pub fn sanitize_log_line(line: &str) -> String {
    let clean: String = line
        .chars()
        .filter(|&c| c >= ' ' && c != '\u{7f}')
        .collect();
    clean.trim().to_owned()
}
