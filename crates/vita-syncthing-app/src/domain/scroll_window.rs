pub fn first_visible(top: usize, visible: usize, len: usize, selected: usize) -> usize {
    let max_first = len.saturating_sub(visible);
    let selected = selected.min(len.saturating_sub(1));
    let first = top.min(max_first);
    if selected < first {
        selected
    } else if selected >= first + visible {
        selected + 1 - visible
    } else {
        first
    }
}

pub fn settle(top: &mut usize, visible: usize, len: usize, selected: usize) {
    *top = first_visible(*top, visible, len, selected);
}

pub fn scroll_by(top: &mut usize, visible: usize, len: usize, selected: &mut usize, rows: i32) {
    if len == 0 {
        *top = 0;
        *selected = 0;
        return;
    }
    let max_first = len.saturating_sub(visible);
    let first = (first_visible(*top, visible, len, *selected) as i64 + rows as i64)
        .clamp(0, max_first as i64) as usize;
    *top = first;
    let last = (first + visible).min(len) - 1;
    *selected = (*selected).clamp(first, last);
}

pub fn clamp_window(top: &mut usize, visible: usize, len: usize, selected: &mut usize) {
    if len == 0 {
        *top = 0;
        *selected = 0;
        return;
    }
    if *selected >= len {
        *selected = len - 1;
    }
    if *selected < *top {
        *top = *selected;
    } else if *selected >= *top + visible {
        *top = *selected + 1 - visible;
    }
}
