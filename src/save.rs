//! Lưu tiến trình: vài số nguyên trong một tệp chữ, hoặc localStorage khi chạy trên web.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Save {
    /// Thu nhập cao nhất trong một ca, nghìn đồng.
    pub best: i32,
}

const FIELDS: usize = 1;

impl Save {
    /// Dữ liệu thiếu hoặc hỏng thì coi như 0.
    fn from_nums(v: [i32; FIELDS]) -> Self {
        let [best] = v.map(|n| n.max(0));
        Save { best }
    }

    fn nums(&self) -> [i32; FIELDS] {
        [self.best]
    }

    pub fn load() -> Self {
        Self::from_nums(store::read())
    }

    pub fn store(&self) {
        store::write(self.nums());
    }

    /// Ghi nhận kết quả một ca; true nếu là kỷ lục mới.
    pub fn finish(&mut self, money: i32) -> bool {
        let record = money > self.best;
        self.best = self.best.max(money);
        record
    }
}

#[cfg(target_arch = "wasm32")]
mod store {
    use super::FIELDS;
    // Định nghĩa trong web/index.html.
    extern "C" {
        fn shipper_load(field: usize) -> i32;
        fn shipper_store(field: usize, value: i32);
    }
    pub fn read() -> [i32; FIELDS] {
        std::array::from_fn(|i| unsafe { shipper_load(i) })
    }
    pub fn write(v: [i32; FIELDS]) {
        for (i, n) in v.into_iter().enumerate() { unsafe { shipper_store(i, n) } }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod store {
    use super::FIELDS;
    use std::path::{Path, PathBuf};
    use std::{env, fs, io};

    fn path() -> Option<PathBuf> {
        let dir = |k| env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let base = dir("XDG_DATA_HOME").or_else(|| dir("APPDATA")).or_else(|| Some(dir("HOME")?.join(".local/share")))?;
        Some(base.join("shipper-sai-gon").join("save.txt"))
    }
    pub fn read() -> [i32; FIELDS] {
        path().map_or([0; FIELDS], |p| read_at(&p))
    }
    pub fn write(v: [i32; FIELDS]) {
        if let Some(Err(e)) = path().map(|p| write_at(&p, v)) { eprintln!("Không lưu được tiến trình: {e}") }
    }
    pub fn read_at(p: &Path) -> [i32; FIELDS] {
        let s = fs::read_to_string(p).unwrap_or_default();
        let mut it = s.split_whitespace().map(|n| n.parse().unwrap_or(0));
        std::array::from_fn(|_| it.next().unwrap_or(0))
    }
    /// Ghi tệp tạm rồi đổi tên, để tắt máy giữa chừng không làm mất bản cũ.
    pub fn write_at(p: &Path, v: [i32; FIELDS]) -> io::Result<()> {
        fs::create_dir_all(p.parent().unwrap())?;
        let tmp = p.with_extension("tmp");
        fs::write(&tmp, v.map(|n| n.to_string()).join(" "))?;
        fs::rename(tmp, p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn best_score_survives_a_restart_and_a_damaged_file() {
        let dir = std::env::temp_dir().join(format!("shipper-test-{}", std::process::id()));
        let file = dir.join("a/save.txt");
        assert_eq!(Save::from_nums(store::read_at(&file)), Save::default());
        let mut s = Save::default();
        assert!(s.finish(250));
        assert!(!s.finish(90));
        store::write_at(&file, s.nums()).unwrap();
        assert_eq!(Save::from_nums(store::read_at(&file)), s);
        std::fs::write(&file, "rác -5").unwrap();
        assert_eq!(Save::from_nums(store::read_at(&file)), Save::default());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
