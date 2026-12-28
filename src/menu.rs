//! Màn hình ngoài lúc lái: tiêu đề, hết ca, cài đặt; và nút lái cho màn hình cảm ứng.
use crate::game::{Game, Input, FINE, UPGRADES};
use crate::save::Save;
use crate::vnd;
use macroquad::prelude::*;
use pho::sim::Bike;
use pho::view::*;

/// Người chơi vừa chọn gì trên màn hình giữa hai ca.
#[derive(PartialEq)]
pub enum Pick {
    Start,
    Settings,
    Buy(usize),
}

/// Biểu tượng tròn: shipper áo xanh chạy ngang mặt trời lặn.
pub fn emblem(x: f32, y: f32, r: f32) {
    let disc = |y: f32, r: f32, c: Color| draw_poly(x, y, 48, r, 0.0, c);
    disc(y, r, INK);
    disc(y, r * 0.94, rgb(0xd9573a));
    // Mặt trời bị cắt vạch dần xuống đường chân trời.
    disc(y - r * 0.08, r * 0.66, AMBER);
    for i in 0..4 {
        let t = i as f32;
        draw_rectangle(x - r * 0.7, y + r * (0.02 + t * 0.15), r * 1.4, r * (0.03 + t * 0.018), rgb(0xd9573a));
    }
    draw_rectangle(x - r * 0.8, y + r * 0.56, r * 1.6, r * 0.07, INK);
    for (i, w) in [0.34, 0.22, 0.28].into_iter().enumerate() {
        draw_rectangle(x - r * 0.88, y - r * (0.22 - i as f32 * 0.2), r * w, r * 0.05, CREAM);
    }
    let green = rgb(0x18a558);
    let look = Look { shirt: green, bike: rgb(0xe9e4d4), helmet: green, cargo: Some(green), rider: true };
    // Hướng (1, -1) trên mặt đất là chạy thẳng sang phải màn hình.
    let cam = Cam { at: Vec2::ZERO, k: r * 0.5, w: x * 2.0, h: (y + r * 0.56) * 2.0, focus: None };
    bike(&cam, &Bike::new(Vec2::ZERO, vec2(1.0, -1.0)), &look);
}

fn logo(st: &Stage, x: f32, y: f32) {
    emblem(x - 108.0, y, 42.0);
    for (s, dy, size, c) in [("SHIPPER", 2.0, 64, AMBER), ("SÀI GÒN", 40.0, 48, CREAM)] {
        for d in [vec2(-2.0, 0.0), vec2(2.0, 0.0), vec2(0.0, -2.0), vec2(0.0, 2.0), vec2(2.0, 3.0)] {
            st.center(s, x + 42.0 + d.x, y + dy + d.y, size, INK);
        }
        st.center(s, x + 42.0, y + dy, size, c);
    }
}

fn shop(st: &Stage, save: &Save, y: f32) -> Option<Pick> {
    st.center(&format!("TIỆM SỬA XE, tiền dành dụm {}", vnd(save.purse)), st.w / 2.0, y + 12.0, 16, AMBER);
    let mut pick = None;
    for (k, (name, effect)) in UPGRADES.iter().enumerate() {
        let price = save.price(k).map_or("đã hết cấp".into(), vnd);
        let s = format!("[{}] {name} cấp {}: {price}, {effect}", k + 1, save.gear[k]);
        let on = save.price(k).is_some_and(|p| p <= save.purse);
        if st.button(&s, Rect::new(st.w / 2.0 - 190.0, y + 18.0 + k as f32 * 26.0, 380.0, 23.0), on) { pick = Some(Pick::Buy(k)) }
    }
    pick
}

fn footer(st: &Stage, y: f32, go: &str) -> Option<Pick> {
    let start = st.button(go, Rect::new(st.w / 2.0 - 190.0, y, 230.0, 28.0), true);
    let settings = st.button("CÀI ĐẶT (ESC)", Rect::new(st.w / 2.0 + 48.0, y, 142.0, 28.0), true);
    if start { Some(Pick::Start) } else { settings.then_some(Pick::Settings) }
}

fn backdrop(st: &Stage) {
    draw_rectangle(0.0, 0.0, st.w, st.h, fade(INK, 0.6));
    panel(st.w / 2.0 - 220.0, 8.0, 440.0, st.h - 16.0);
}

pub fn title(st: &Stage, save: &Save, touch: bool) -> Option<Pick> {
    backdrop(st);
    logo(st, st.w / 2.0, 58.0);
    let keys = if touch { "Lái bằng các nút trên màn hình, xoay ngang máy." } else { "W/S ga, phanh    A/D bẻ lái    SPACE bấm còi" };
    for (i, l) in [
        keys,
        "Nhận món, giao cho khách trước khi nguội.",
        "Leo lề, vượt đỏ, ngược chiều: nhanh hơn thật,",
        &format!("nhưng CSGT thấy là phạt {}.", vnd(FINE)),
        "Tông xe làm hỏng món, khách trừ tiền.",
        &format!("Kỷ lục một ca: {}", vnd(save.best)),
    ].into_iter().enumerate() {
        st.center(l, st.w / 2.0, 122.0 + i as f32 * 15.0, 16, CREAM);
    }
    let buy = shop(st, save, 204.0);
    footer(st, 312.0, "BẮT ĐẦU CA 5 PHÚT (ENTER)").or(buy)
}

pub fn over(st: &Stage, save: &Save, g: &Game, record: bool) -> Option<Pick> {
    backdrop(st);
    st.center("HẾT CA", st.w / 2.0, 56.0, 48, AMBER);
    let (income, col) = if record { (format!("KỶ LỤC MỚI: {}!", vnd(g.money)), LIME2) } else {
        (format!("Thu nhập: {}   (cao nhất: {})", vnd(g.money), vnd(save.best)), CREAM)
    };
    st.center(&income, st.w / 2.0, 92.0, 16, col);
    st.center(&format!("Giao xong {} đơn, trễ {} đơn", g.done, g.failed), st.w / 2.0, 112.0, 16, CREAM);
    st.center(&format!("Bị phạt {} lần, va quẹt {} lần", g.fines, g.bumps), st.w / 2.0, 132.0, 16, CREAM);
    let buy = shop(st, save, 180.0);
    footer(st, 296.0, "CHẠY CA MỚI (ENTER)").or(buy)
}

/// Màn hình cài đặt, cũng là tạm dừng. Trả về true khi người chơi đóng lại.
pub fn settings(st: &Stage, save: &mut Save, row: &mut usize) -> bool {
    let old = *save;
    backdrop(st);
    st.center("CÀI ĐẶT", st.w / 2.0, 56.0, 48, AMBER);
    const ROWS: [&str; 4] = ["Âm lượng còi, tuýt còi", "Tiếng máy xe", "Rung khi va chạm", "Toàn màn hình"];
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) { *row = (*row + ROWS.len() - 1) % ROWS.len() }
    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) { *row = (*row + 1) % ROWS.len() }
    for (i, name) in ROWS.into_iter().enumerate() {
        let y = 90.0 + i as f32 * 42.0;
        let picked = *row == i;
        if picked { draw_rectangle(st.w / 2.0 - 204.0, y - 4.0, 408.0, 38.0, fade(AMBER, 0.14)) }
        st.text(name, st.w / 2.0 - 192.0, y + 20.0, 16, if picked { AMBER } else { CREAM });
        let (less, more) = if i < 2 { ("-", "+") } else { ("TẮT", "BẬT") };
        let minus = st.button(less, Rect::new(st.w / 2.0 + 20.0, y, 40.0, 30.0), true);
        let plus = st.button(more, Rect::new(st.w / 2.0 + 150.0, y, 40.0, 30.0), true);
        if minus || plus { *row = i }
        let minus = minus || picked && (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A));
        let plus = plus || picked && (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D));
        let mid = st.w / 2.0 + 105.0;
        match i {
            0 | 1 => {
                save.adjust(i, plus as i32 - minus as i32);
                let v = save.volume(i);
                bar(mid - 36.0, y + 11.0, 72.0, 8.0, v, if v > 0.0 { LIME2 } else { RED2 });
            }
            2 => {
                if minus || plus { save.steady = minus }
                st.center(if save.steady { "đang tắt" } else { "đang bật" }, mid, y + 20.0, 16, CREAM);
            }
            // Trình duyệt tự thoát toàn màn hình được nên không ghi nhớ trạng thái.
            _ => if minus || plus { set_fullscreen(plus) },
        }
    }
    if *save != old { save.store() }
    st.center("Mũi tên để chọn và chỉnh, hoặc bấm nút", st.w / 2.0, 280.0, 16, fade(CREAM, 0.7));
    st.button("ĐÓNG (ESC)", Rect::new(st.w / 2.0 - 80.0, 302.0, 160.0, 30.0), true)
}

/// Nút lái cảm ứng: tâm x, y và bán kính, theo thứ tự trái, phải, phanh, ga, còi.
const PADS: [(f32, f32, f32); 5] =
    [(48.0, 306.0, 40.0), (142.0, 306.0, 40.0), (496.0, 314.0, 36.0), (588.0, 302.0, 44.0), (592.0, 210.0, 28.0)];

fn pressed(points: &[Vec2]) -> [bool; 5] {
    // Rộng tay hơn hình vẽ một chút vì ngón tay che mất nút.
    PADS.map(|(x, y, r)| points.iter().any(|p| p.distance(vec2(x, y)) < r + 6.0))
}

pub fn pads(st: &Stage) -> Input {
    let points: Vec<Vec2> = touches().iter()
        .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
        // Khác với chuột, tọa độ chạm tính bằng điểm ảnh thật.
        .map(|t| st.point(t.position / screen_dpi_scale()))
        .collect();
    let [left, right, brake, gas, horn] = pressed(&points);
    Input { gas, brake, left, right, horn }
}

pub fn draw_pads(st: &Stage, i: &Input) {
    for ((x, y, r), on) in PADS.into_iter().zip([i.left, i.right, i.brake, i.gas, i.horn]) {
        draw_circle(x, y, r, fade(INK, if on { 0.8 } else { 0.5 }));
        draw_circle_lines(x, y, r, 2.0, fade(if on { AMBER } else { CREAM }, 0.8));
    }
    for (k, side) in [(0, -1.0), (1, 1.0)] {
        let (x, y, _) = PADS[k];
        draw_triangle(vec2(x + side * 18.0, y), vec2(x - side * 12.0, y - 16.0), vec2(x - side * 12.0, y + 16.0), CREAM);
    }
    for (k, s) in [(2, "PHANH"), (3, "GA"), (4, "CÒI")] { st.center(s, PADS[k].0, PADS[k].1 + 5.0, 16, CREAM) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_thumbs_can_steer_and_throttle_without_pads_overlapping() {
        for (i, a) in PADS.iter().enumerate() {
            let one = pressed(&[vec2(a.0, a.1)]);
            assert_eq!(one.iter().filter(|&&b| b).count(), 1);
            assert!(one[i]);
            for b in &PADS[..i] {
                assert!(vec2(a.0, a.1).distance(vec2(b.0, b.1)) > a.2 + b.2 + 6.0, "hai nút quá sát");
            }
        }
        assert_eq!(pressed(&[vec2(48.0, 306.0), vec2(588.0, 302.0)]), [true, false, false, true, false]);
        assert_eq!(pressed(&[vec2(320.0, 180.0)]), [false; 5]);
    }
}
