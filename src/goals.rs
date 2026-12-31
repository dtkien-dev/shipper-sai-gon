//! Mục tiêu để chơi tiếp: nhiệm vụ từng ca, thành tích mở một lần, và các bước của ca tập lái.
use crate::game::Game;
use crate::lang::Text;
use crate::save::Save;

/// Các số đếm trong ca mà nhiệm vụ dựa vào, là vị trí trong `Game::runs`.
pub const DONE: usize = 0;
/// Ba chuỗi đơn liên tiếp, đứt khi va quẹt, bị phạt, trễ đơn.
pub const NO_BUMP: usize = 1;
pub const NO_FINE: usize = 2;
pub const NO_LATE: usize = 3;
pub const WET: usize = 4;
/// Giao khi còn ít nhất nửa thời gian.
pub const EARLY: usize = 5;

/// Nhiệm vụ của số đếm cùng vị trí: tên, số đơn cần đạt, tiền thưởng (nhân theo mức độ khó).
pub const MISSIONS: [(Text, u32, i32); 6] = [
    (("Giao 5 đơn trong ca", "Deliver 5 orders"), 5, 80),
    (("3 đơn liền không va quẹt", "3 in a row, no crash"), 3, 80),
    (("4 đơn liền không bị phạt", "4 in a row, no fine"), 4, 60),
    (("4 đơn liền không bị trễ", "4 in a row, none late"), 4, 80),
    (("Giao 2 đơn lúc trời mưa", "Deliver 2 in the rain"), 2, 60),
    (("3 đơn còn nửa thời gian", "3 with half time left"), 3, 60),
];

pub struct Medal {
    pub name: Text,
    pub note: Text,
    pub pay: i32,
    /// Xét lúc hết ca, sau khi ca đó đã cộng vào tiến trình.
    got: fn(&Game, &Save) -> bool,
}

/// Bản lưu nhớ theo vị trí trong bảng, nên chỉ thêm vào cuối, không đổi thứ tự.
pub const MEDALS: [Medal; 9] = [
    Medal { name: ("Cuốc đầu tiên", "First delivery"), note: ("giao xong 1 đơn", "deliver 1 order"), pay: 30, got: |g, _| g.done >= 1 },
    Medal { name: ("Shipper chăm chỉ", "Hard worker"), note: ("giao 6 đơn trong một ca", "6 orders in one shift"), pay: 50, got: |g, _| g.done >= 6 },
    Medal { name: ("Tay lái lụa", "Smooth rider"), note: ("ca từ 3 đơn, không va quẹt", "3+ orders, no crash all shift"), pay: 80, got: |g, _| g.done >= 3 && g.bumps == 0 },
    Medal { name: ("Công dân gương mẫu", "Model citizen"), note: ("ca từ 4 đơn, không bị phạt", "4+ orders, no fine all shift"), pay: 50, got: |g, _| g.done >= 4 && g.fines == 0 },
    Medal { name: ("Đúng hẹn", "Always on time"), note: ("ca từ 4 đơn, không đơn nào trễ", "4+ orders, none late"), pay: 50, got: |g, _| g.done >= 4 && g.failed == 0 },
    Medal { name: ("Đội mưa", "Rain rider"), note: ("giao 3 đơn trong mưa một ca", "3 orders in the rain, one shift"), pay: 50, got: |g, _| g.runs[WET] >= 3 },
    Medal { name: ("Ca bội thu", "Payday"), note: ("kiếm 400 nghìn một ca", "earn 400,000đ in one shift"), pay: 50, got: |g, _| g.money >= 400 },
    Medal { name: ("Trùm kẹt xe", "Jam master"), note: ("giao 4 đơn ở mức khó", "4 orders in a hard shift"), pay: 100, got: |g, _| g.level == 2 && g.done >= 4 },
    Medal { name: ("Shipper kỳ cựu", "Veteran"), note: ("giao tổng cộng 50 đơn", "50 orders in total"), pay: 100, got: |_, s| s.total >= 50 },
];

/// Trao các thành tích vừa đạt và cộng tiền thưởng; trả về các bit mới mở.
pub fn award(save: &mut Save, g: &Game) -> i32 {
    save.total += g.done as i32;
    let mut new = 0;
    for (k, m) in MEDALS.iter().enumerate() {
        if save.medals & 1 << k == 0 && (m.got)(g, save) {
            new |= 1 << k;
            save.purse += m.pay;
        }
    }
    save.medals |= new;
    new
}

/// Lời chỉ ở từng bước tập lái, theo cách lái: bàn phím, nút cảm ứng, theo hướng màn hình.
pub const LESSON: [[Text; 3]; 5] = [
    [("Giữ W để chạy tới", "Hold W to ride"), ("Giữ nút GA để chạy tới", "Hold GAS to ride"), ("Giữ nút theo hướng muốn chạy", "Hold the direction you want to go")],
    [("Vừa chạy vừa giữ A hoặc D để bẻ lái", "While riding, hold A or D to steer"), ("Vừa chạy vừa giữ mũi tên để bẻ lái", "While riding, hold an arrow to steer"), ("Giữ hướng khác để rẽ", "Hold another direction to turn")],
    [("Giữ S để thắng lại", "Hold S to brake"), ("Giữ nút PHANH để thắng lại", "Hold BRAKE to slow down"), ("Buông hết nút để thắng lại", "Let go of everything to brake")],
    [("Theo mũi tên vàng, dừng ở vòng tròn", "Follow yellow arrows, stop in the ring"); 3],
    [("Theo mũi tên xanh, giao món cho khách", "Follow green arrows to the customer"); 3],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medals_pay_once_and_old_ones_stay() {
        let mut g = Game::new(5, [0; 3], 1);
        let mut s = Save::default();
        assert_eq!((award(&mut s, &g), s.purse), (0, 0), "ca trắng tay không có gì");
        (g.done, g.bumps) = (3, 0);
        assert_eq!((award(&mut s, &g), s.purse), (0b101, 110));
        assert_eq!((award(&mut s, &g), s.purse), (0, 110));
        s.total = 47;
        g.bumps = 1;
        assert_eq!((award(&mut s, &g), s.medals), (1 << 8, 1 << 8 | 0b101));
    }

    #[test]
    fn goal_texts_fit_their_places_in_both_languages() {
        let fits = |(vi, en): Text, max| assert!(vi.chars().count() <= max && en.chars().count() <= max, "{vi}, {en}");
        for (name, ..) in MISSIONS { fits(name, 26) }
        for m in &MEDALS {
            fits(m.name, 19);
            fits(m.note, 31);
        }
        for s in LESSON.into_iter().flatten() { fits(s, 40) }
    }
}
