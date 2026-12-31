//! Tiến trình giữa các ca: vài số nguyên trong một tệp chữ, hoặc localStorage khi chạy trên web.
use crate::game::Gear;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Save {
    /// Thu nhập cao nhất trong một ca ở từng mức độ khó, nghìn đồng.
    pub best: [i32; 3],
    /// Tiền dành dụm để nâng cấp xe.
    pub purse: i32,
    pub gear: Gear,
    /// Số nấc vặn nhỏ của còi và của tiếng máy: 0 là to nhất, để tệp cũ thiếu số vẫn có tiếng.
    quiet: [i32; 2],
    /// Tắt rung màn hình.
    pub steady: bool,
    /// Mức độ khó chọn lần trước.
    pub level: usize,
    /// Lái theo hướng trên màn hình thay vì theo đầu xe.
    pub screen: bool,
    pub english: bool,
    /// Đã tập lái (hoặc bỏ qua), bấm chơi là vào thẳng chọn mức.
    pub learned: bool,
    /// Tổng số đơn đã giao từ trước tới giờ.
    pub total: i32,
    /// Mỗi bit là một thành tích đã mở trong MEDALS.
    pub medals: i32,
}

const FIELDS: usize = 16;
/// Số nấc âm lượng.
const LOUD: i32 = 5;
/// Giá lên từng cấp, nghìn đồng.
const PRICES: [i32; 3] = [100, 200, 300];
const TOP: i32 = PRICES.len() as i32;

impl Save {
    /// Dữ liệu thiếu hoặc hỏng thì coi như 0.
    fn from_nums(v: [i32; FIELDS]) -> Self {
        // Kỷ lục từ trước khi có mức độ khó được tính cho mức trung bình.
        let [medium, purse, a, b, c, horn, engine, steady, level, screen, easy, hard, english, learned, total, medals] = v.map(|n| n.max(0));
        Save {
            best: [easy, medium, hard], purse, gear: [a, b, c].map(|n| n.min(TOP)),
            quiet: [horn, engine].map(|n| n.min(LOUD)), steady: steady > 0,
            level: level.min(2) as usize, screen: screen > 0, english: english > 0,
            // Người đã có kỷ lục từ bản cũ thì khỏi tập lại.
            learned: learned + easy + medium + hard > 0, total, medals,
        }
    }

    fn nums(&self) -> [i32; FIELDS] {
        let [a, b, c] = self.gear;
        let [horn, engine] = self.quiet;
        let [easy, medium, hard] = self.best;
        [medium, self.purse, a, b, c, horn, engine, self.steady as i32, self.level as i32, self.screen as i32, easy, hard, self.english as i32,
            self.learned as i32, self.total, self.medals]
    }

    pub fn load() -> Self {
        Self::from_nums(store::read())
    }

    pub fn store(&self) {
        store::write(self.nums());
    }

    /// Ghi nhận kết quả một ca; true nếu là kỷ lục mới.
    pub fn finish(&mut self, money: i32, level: usize) -> bool {
        let record = money > self.best[level];
        self.best[level] = self.best[level].max(money);
        self.purse = (self.purse + money).max(0);
        self.learned = true;
        record
    }

    /// Âm lượng 0..1 của còi (0) hoặc tiếng máy (1).
    pub fn volume(&self, k: usize) -> f32 {
        1.0 - self.quiet[k] as f32 / LOUD as f32
    }

    pub fn adjust(&mut self, k: usize, up: i32) {
        self.quiet[k] = (self.quiet[k] - up).clamp(0, LOUD);
    }

    /// Giá lên cấp kế tiếp của món đồ k, None nếu đã hết cấp.
    pub fn price(&self, k: usize) -> Option<i32> {
        PRICES.get(self.gear[k] as usize).copied()
    }

    /// Mua một cấp cho món đồ k; false nếu hết cấp hoặc không đủ tiền.
    pub fn buy(&mut self, k: usize) -> bool {
        let Some(p) = self.price(k).filter(|&p| p <= self.purse) else { return false };
        self.purse -= p;
        self.gear[k] += 1;
        true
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
        assert!(s.finish(250, 0));
        assert!(!s.finish(90, 0));
        assert!(s.finish(90, 2), "mỗi mức một kỷ lục");
        store::write_at(&file, s.nums()).unwrap();
        assert_eq!(Save::from_nums(store::read_at(&file)), s);
        std::fs::write(&file, "rác -5").unwrap();
        assert_eq!(Save::from_nums(store::read_at(&file)), Save::default());
        std::fs::write(&file, "312").unwrap();
        assert_eq!(Save::from_nums(store::read_at(&file)), Save { best: [0, 312, 0], learned: true, ..Default::default() });
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn settings_are_kept_and_old_saves_start_loud() {
        let mut s = Save::from_nums([312, 40, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!((s.volume(0), s.volume(1), s.steady), (1.0, 1.0, false));
        s.adjust(0, 1);
        assert_eq!(s.volume(0), 1.0);
        for _ in 0..9 { s.adjust(1, -1) }
        (s.steady, s.level, s.screen, s.english, s.total, s.medals) = (true, 2, true, true, 12, 0b101);
        assert_eq!((s.volume(0), s.volume(1)), (1.0, 0.0));
        assert_eq!(Save::from_nums(s.nums()), s);
    }

    #[test]
    fn upgrades_cost_savings_and_stop_at_the_top_level() {
        let mut s = Save { purse: 310, ..Default::default() };
        assert!(s.buy(1) && s.buy(1));
        assert_eq!((s.purse, s.gear), (10, [0, 2, 0]));
        assert!(!s.buy(1) && !s.buy(0), "không đủ tiền");
        s.purse = 9999;
        assert!(s.buy(1) && !s.buy(1), "hết cấp");
        assert_eq!(s.purse, 9999 - 300);
        s.finish(-20000, 1);
        assert_eq!(s.purse, 0);
    }
}
