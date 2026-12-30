//! Ngôn ngữ đang chọn. Mỗi câu viết sẵn cả hai thứ tiếng ngay tại chỗ dùng.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// Một câu bằng tiếng Việt và tiếng Anh.
pub type Text = (&'static str, &'static str);

pub fn set(english: bool) {
    ENGLISH.store(english, Relaxed);
}

pub fn english() -> bool {
    ENGLISH.load(Relaxed)
}

pub fn t((vi, en): Text) -> &'static str {
    if english() { en } else { vi }
}

/// Số tiền tính bằng nghìn đồng.
pub fn vnd(v: i32) -> String {
    format!("{v}{}000đ", t((".", ",")))
}
