//! Màn hình ngoài lúc lái: tiêu đề, hết ca, cài đặt; và nút lái cho màn hình cảm ứng.
use crate::game::{Game, Input, FINE, LEVELS, UPGRADES};
use crate::goals::{MEDALS, MISSIONS};
use crate::lang::{english, t, vnd, Text};
use crate::save::Save;
use macroquad::prelude::*;
use pho::sim::Bike;
use pho::view::*;

/// Người chơi vừa chọn gì trên màn hình giữa hai ca.
#[derive(PartialEq)]
pub enum Pick {
    Start,
    Settings,
    Buy(usize),
    /// Vào ca với mức độ khó đang chọn.
    Go,
    Back,
    Guide,
    Medals,
    Lesson,
    /// Bỏ qua ca tập lái.
    Skip,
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
    st.center(&format!("{} {}", t(("TIỆM SỬA XE, tiền dành dụm", "GARAGE, savings")), vnd(save.purse)), st.w / 2.0, y + 12.0, 16, AMBER);
    let mut pick = None;
    for (k, (name, effect)) in UPGRADES.iter().enumerate() {
        let price = save.price(k).map_or(t(("đã hết cấp", "maxed out")).into(), vnd);
        let s = format!("[{}] {} {} {}: {price}, {}", k + 1, t(*name), t(("cấp", "level")), save.gear[k], t(*effect));
        let on = save.price(k).is_some_and(|p| p <= save.purse);
        if st.button(&s, Rect::new(st.w / 2.0 - 190.0, y + 18.0 + k as f32 * 26.0, 380.0, 23.0), on) { pick = Some(Pick::Buy(k)) }
    }
    pick
}

const GUIDE_KEY: Text = ("HƯỚNG DẪN (H)", "GUIDE (H)");

fn footer(st: &Stage, y: f32, go: &str) -> Option<Pick> {
    let x = st.w / 2.0 - 190.0;
    if st.button(go, Rect::new(x, y, 180.0, 28.0), true) { return Some(Pick::Start) }
    if st.button(t(GUIDE_KEY), Rect::new(x + 188.0, y, 92.0, 28.0), true) { return Some(Pick::Guide) }
    st.button(t(("CÀI ĐẶT (ESC)", "OPTIONS (ESC)")), Rect::new(x + 288.0, y, 92.0, 28.0), true).then_some(Pick::Settings)
}

fn backdrop(st: &Stage) {
    draw_rectangle(0.0, 0.0, st.w, st.h, fade(INK, 0.6));
    panel(st.w / 2.0 - 220.0, 8.0, 440.0, st.h - 16.0);
}

pub fn title(st: &Stage, save: &Save, touch: bool) -> Option<Pick> {
    backdrop(st);
    logo(st, st.w / 2.0, 58.0);
    let keys = match (touch, save.screen) {
        (true, _) => ("Lái bằng các nút trên màn hình, xoay ngang máy.", "Ride with the on-screen buttons, phone sideways."),
        (_, true) => ("W/A/S/D hướng muốn chạy, buông là thắng    SPACE còi", "W/A/S/D where to go, release to brake    SPACE horn"),
        _ => ("W/S ga, phanh    A/D bẻ lái    SPACE bấm còi", "W/S gas, brake    A/D steer    SPACE horn"),
    };
    for (i, l) in [
        t(keys),
        t(("Nhận món, giao cho khách trước khi nguội.", "Pick up food, deliver it before it gets cold.")),
        t(("Leo lề, vượt đỏ, ngược chiều: nhanh hơn thật,", "Sidewalks, red lights, wrong way: faster indeed,")),
        &format!("{} {}.", t(("nhưng CSGT thấy là phạt", "but if a cop sees you, the fine is")), vnd(FINE)),
        t(("Tông xe làm hỏng món, khách trừ tiền.", "Crashes spoil the food and cut your pay.")),
    ].into_iter().enumerate() {
        st.center(l, st.w / 2.0, 122.0 + i as f32 * 15.0, 16, CREAM);
    }
    let medals = format!("{} {}/{} (T)   {} {}", t(("THÀNH TÍCH", "ACHIEVEMENTS")), save.medals.count_ones(), MEDALS.len(),
        t(("KỶ LỤC", "BEST")), vnd(save.best.into_iter().max().unwrap_or(0)));
    let medals = st.button(&medals, Rect::new(st.w / 2.0 - 150.0, 186.0, 300.0, 20.0), true).then_some(Pick::Medals);
    let buy = shop(st, save, 207.0).or(medals);
    footer(st, 312.0, t(("BẮT ĐẦU CA 5 PHÚT (ENTER)", "START 5-MIN SHIFT (ENTER)"))).or(buy)
}

/// Chọn mức độ khó trước khi vào ca. Phím Enter do vòng lặp chính nhận.
pub fn levels(st: &Stage, save: &mut Save) -> Option<Pick> {
    backdrop(st);
    st.center(t(("CHỌN ĐỘ KHÓ", "DIFFICULTY")), st.w / 2.0, 56.0, 48, AMBER);
    let mut pick = None;
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) { save.level = (save.level + 2) % 3 }
    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) { save.level = (save.level + 1) % 3 }
    for (k, (l, key)) in LEVELS.iter().zip([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]).enumerate() {
        let y = 80.0 + k as f32 * 60.0;
        if save.level == k { draw_rectangle(st.w / 2.0 - 204.0, y - 5.0, 408.0, 56.0, fade(AMBER, 0.2)) }
        if st.button(&format!("[{}] {}", k + 1, t(l.name)), Rect::new(st.w / 2.0 - 198.0, y, 396.0, 28.0), true) || is_key_pressed(key) {
            save.level = k;
            pick = Some(Pick::Go);
        }
        st.center(&format!("{}. {} {}", t(l.note), t(("Kỷ lục", "Best")), vnd(save.best[k])), st.w / 2.0, y + 43.0, 16, CREAM);
    }
    st.center(t(("Thấy ngược tay? Bật lái theo màn hình trong CÀI ĐẶT", "Steering feels reversed? Turn on screen steering in OPTIONS")), st.w / 2.0, 276.0, 16, fade(CREAM, 0.7));
    if st.button(t(("VÀO CA (ENTER)", "GO (ENTER)")), Rect::new(st.w / 2.0 - 190.0, 296.0, 180.0, 28.0), true) { pick = Some(Pick::Go) }
    if st.button(t(("TẬP LÁI (L)", "LESSON (L)")), Rect::new(st.w / 2.0 - 2.0, 296.0, 92.0, 28.0), true) { pick = Some(Pick::Lesson) }
    if st.button(t(("QUAY LẠI (ESC)", "BACK (ESC)")), Rect::new(st.w / 2.0 + 98.0, 296.0, 92.0, 28.0), true) { pick = Some(Pick::Back) }
    pick
}

pub fn over(st: &Stage, save: &Save, g: &Game, record: bool, medals: i32) -> Option<Pick> {
    backdrop(st);
    let next = t(("CHẠY CA MỚI (ENTER)", "NEW SHIFT (ENTER)"));
    if g.lesson.is_some() {
        st.center(t(("BIẾT LÁI RỒI!", "YOU CAN RIDE!")), st.w / 2.0, 56.0, 48, AMBER);
        for (l, y) in [
            (("Tiền ca tập không tính. Ca thật dài 5 phút, đơn nào cũng có hạn giờ.", "Practice pay is not kept. Real shifts last 5 minutes, orders expire."), 96.0),
            (("Leo lề, vượt đỏ, ngược chiều mà CSGT thấy là bị phạt.", "Sidewalks, red lights and wrong way get you fined near cops."), 116.0),
            (("Mỗi ca có một nhiệm vụ, làm xong được thưởng thêm.", "Each shift has a mission that pays a bonus."), 136.0),
        ] { st.center(t(l), st.w / 2.0, y, 16, CREAM) }
        let buy = shop(st, save, 180.0);
        return footer(st, 296.0, next).or(buy);
    }
    st.center(t(("HẾT CA", "SHIFT OVER")), st.w / 2.0, 56.0, 48, AMBER);
    let (income, col) = if record { (format!("{}: {}!", t(("KỶ LỤC MỚI", "NEW RECORD")), vnd(g.money)), LIME2) } else {
        (format!("{}: {}   ({}: {})", t(("Thu nhập", "Income")), vnd(g.money), t(("cao nhất", "best")), vnd(save.best[g.level])), CREAM)
    };
    st.center(&income, st.w / 2.0, 92.0, 16, col);
    let (level, done, late, fines, bumps) = (t(LEVELS[g.level].name), g.done, g.failed, g.fines, g.bumps);
    let lines = if english() {
        [format!("{level}: {done} delivered, {late} late"), format!("Fines: {fines}, crashes: {bumps}")]
    } else {
        [format!("Mức {level}: giao xong {done} đơn, trễ {late} đơn"), format!("Bị phạt {fines} lần, va quẹt {bumps} lần")]
    };
    for (l, y) in lines.iter().zip([108.0, 124.0]) { st.center(l, st.w / 2.0, y, 16, CREAM) }
    let (state, col) = if g.mission_done { (format!("+{}", vnd(g.bonus())), LIME2) } else { (t(("chưa xong", "not done")).into(), CREAM) };
    st.center(&format!("{}: {}, {state}", t(("Nhiệm vụ", "Mission")), t(MISSIONS[g.mission].0)), st.w / 2.0, 140.0, 16, col);
    let won: Vec<_> = MEDALS.iter().enumerate().filter(|(k, _)| medals >> k & 1 == 1).map(|(_, m)| m).collect();
    if let [first, rest @ ..] = &won[..] {
        // Mở nhiều cái một lúc thì chỉ nêu tên cái đầu cho vừa một dòng.
        let more = if rest.is_empty() { String::new() } else { format!(" (+{})", rest.len()) };
        let pay: i32 = won.iter().map(|m| m.pay).sum();
        st.center(&format!("{}: {}{more}, +{}", t(("Thành tích mới", "New achievement")), t(first.name), vnd(pay)), st.w / 2.0, 160.0, 16, LIME2);
    }
    let buy = shop(st, save, 180.0);
    footer(st, 296.0, next).or(buy)
}

/// Các trang hướng dẫn: tên trang rồi từng dòng kèm màu. {fine} và {v} được thay lúc vẽ.
const GUIDE: [(Text, &[(Color, Text)]); 3] = [
    (("HƯỚNG DẪN CHƠI", "HOW TO PLAY"), &[
        (AMBER, ("MỤC TIÊU", "GOAL")),
        (CREAM, ("Ca dài 5 phút: lấy món ở quán, giao cho khách trước khi hết giờ.", "In a 5-minute shift, pick up food and deliver it in time.")),
        (CREAM, ("Vào vòng tròn, chạy dưới 14 km/h là lấy hoặc giao được món.", "Enter the circle below 14 km/h to pick up or deliver.")),
        (CREAM, ("Giao sớm được thêm tiền tip, món bị đổ thì trừ tiền.", "Early deliveries earn tips, spilled food costs you.")),
        (AMBER, ("ĐIỀU KHIỂN", "CONTROLS")),
        (CREAM, ("W/S ga, phanh   A/D bẻ lái   SPACE còi   ESC tạm dừng", "W/S gas, brake   A/D steer   SPACE horn   ESC pause")),
        (CREAM, ("Lái theo màn hình: phím là hướng chạy, buông là thắng.", "Screen steering: keys are directions, release to brake.")),
        (CREAM, ("Điện thoại: chạm vào màn hình là hiện nút lái.", "On phones, touch the screen to show the buttons.")),
        (AMBER, ("TRÊN BẢN ĐỒ NHỎ", "ON THE MINIMAP")),
        (AMBER, ("Chấm vàng: quán cần tới lấy món", "Yellow dot: shop to pick up from")),
        (LIME2, ("Chấm xanh lá: khách đang chờ giao", "Green dot: customer waiting")),
        (RED2, ("Ô đỏ: chốt CSGT", "Red square: traffic police")),
        (BLUE2, ("Đường xanh dương: đang ngập, xe chạy chậm", "Blue road: flooded, slows you down")),
    ]),
    (("THÔNG TIN GAME", "ABOUT THE GAME"), &[
        (AMBER, ("LUẬT ĐƯỜNG", "ROAD RULES")),
        (CREAM, ("Leo lề, vượt đèn đỏ, ngược chiều mà CSGT thấy:", "Sidewalk, red light or wrong way in sight of a cop:")),
        (CREAM, ("phạt {fine} và bị giữ xe 3 giây.", "a {fine} fine and 3 seconds of waiting.")),
        (CREAM, ("Bấm còi để xe phía trước dạt ra. Tông mạnh là đổ món.", "Honk to clear the way. Hard crashes spill the food.")),
        (CREAM, ("Mỗi ca có một cơn mưa: đường trơn, vài đoạn bị ngập.", "It rains once a shift: slippery and partly flooded.")),
        (AMBER, ("TIẾN TRÌNH", "PROGRESS")),
        (CREAM, ("Xong 2 đơn thì chở được hai đơn cùng lúc, xong 5 đơn thì ba.", "Two orders at once after 2 deliveries, three after 5.")),
        (CREAM, ("Tiền dành dụm dùng để nâng cấp máy, lốp, thùng.", "Spend savings on a better engine, tires and box.")),
        (CREAM, ("Ba mức độ khó, mỗi mức một kỷ lục riêng.", "Three difficulty levels, each with its own record.")),
        (CREAM, ("Nhiệm vụ mỗi ca và thành tích đều có tiền thưởng.", "Shift missions and achievements pay bonuses.")),
        (AMBER, ("VỀ GAME", "CREDITS")),
        (CREAM, ("Shipper Sài Gòn {v}, viết bằng Rust và macroquad.", "Shipper Sài Gòn {v}, made with Rust and macroquad.")),
        (CREAM, ("Phông chữ VT323, giấy phép OFL.", "VT323 font, OFL license.")),
        (CREAM, ("dtkien-dev.github.io/shipper-sai-gon", "dtkien-dev.github.io/shipper-sai-gon")),
    ]),
    // Các dòng lấy từ MEDALS vì còn tùy đã mở hay chưa.
    (("THÀNH TÍCH", "ACHIEVEMENTS"), &[]),
];

pub const MEDAL_PAGE: usize = 2;

/// Hướng dẫn chơi và thông tin game. Phím ESC do vòng lặp chính nhận.
pub fn guide(st: &Stage, save: &Save, page: &mut usize) -> Option<Pick> {
    backdrop(st);
    if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) { *page = (*page + GUIDE.len() - 1) % GUIDE.len() }
    if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) { *page = (*page + 1) % GUIDE.len() }
    let (title, lines) = GUIDE[*page];
    st.center(t(title), st.w / 2.0, 56.0, 48, AMBER);
    for (i, (c, l)) in lines.iter().enumerate() {
        let s = t(*l).replace("{fine}", &vnd(FINE)).replace("{v}", env!("CARGO_PKG_VERSION"));
        st.text(&s, st.w / 2.0 - 208.0, 78.0 + i as f32 * 17.0, 16, *c);
    }
    if *page == MEDAL_PAGE {
        for (k, m) in MEDALS.iter().enumerate() {
            let (x, y) = (st.w / 2.0 - 208.0, 84.0 + k as f32 * 22.0);
            let got = save.medals >> k & 1 == 1;
            let c = if got { LIME2 } else { CREAM };
            st.text(&format!("[{}] {}", if got { "x" } else { " " }, t(m.name)), x, y, 16, c);
            st.text(t(m.note), x + 156.0, y, 16, c);
            st.text(&vnd(m.pay), x + 362.0, y, 16, c);
        }
        st.center(&format!("{}: {}", t(("Tổng số đơn đã giao", "Orders delivered so far")), save.total), st.w / 2.0, 290.0, 16, AMBER);
    }
    let next = (*page + 1) % GUIDE.len();
    let other = format!("{} (A/D)", t(GUIDE[next].0));
    if st.button(&other, Rect::new(st.w / 2.0 - 190.0, 306.0, 186.0, 30.0), true) { *page = next }
    st.button(t(("ĐÓNG (ESC)", "CLOSE (ESC)")), Rect::new(st.w / 2.0 + 4.0, 306.0, 186.0, 30.0), true).then_some(Pick::Back)
}

/// Màn hình cài đặt, cũng là tạm dừng. Trả về Back khi người chơi đóng lại.
pub fn settings(st: &Stage, save: &mut Save, row: &mut usize) -> Option<Pick> {
    let old = *save;
    backdrop(st);
    st.center(t(("CÀI ĐẶT", "OPTIONS")), st.w / 2.0, 50.0, 48, AMBER);
    const ROWS: [Text; 6] = [
        ("Ngôn ngữ / Language", "Ngôn ngữ / Language"),
        ("Âm lượng còi, va chạm, mưa", "Horn, crash, rain volume"),
        ("Âm lượng tiếng máy xe", "Engine volume"),
        ("Rung khi va chạm", "Screen shake"),
        ("Lái theo hướng màn hình", "Screen steering"),
        ("Toàn màn hình", "Fullscreen"),
    ];
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) { *row = (*row + ROWS.len() - 1) % ROWS.len() }
    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) { *row = (*row + 1) % ROWS.len() }
    for (i, name) in ROWS.into_iter().enumerate() {
        let y = 68.0 + i as f32 * 36.0;
        let picked = *row == i;
        if picked { draw_rectangle(st.w / 2.0 - 204.0, y - 3.0, 408.0, 34.0, fade(AMBER, 0.14)) }
        st.text(t(name), st.w / 2.0 - 192.0, y + 18.0, 16, if picked { AMBER } else { CREAM });
        let (less, more) = match i {
            0 => ("VIỆT", "ENG"),
            1 | 2 => ("-", "+"),
            _ => (t(("TẮT", "OFF")), t(("BẬT", "ON"))),
        };
        let minus = st.button(less, Rect::new(st.w / 2.0 + 20.0, y, 40.0, 28.0), true);
        let plus = st.button(more, Rect::new(st.w / 2.0 + 150.0, y, 40.0, 28.0), true);
        if minus || plus { *row = i }
        let minus = minus || picked && (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A));
        let plus = plus || picked && (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D));
        let pressed = minus || plus;
        let mid = st.w / 2.0 + 105.0;
        let state = |on: bool| t(if on { ("đang bật", "on") } else { ("đang tắt", "off") });
        let now = match i {
            0 => {
                if pressed { save.english = plus }
                if save.english { "English" } else { "Tiếng Việt" }
            }
            1 | 2 => {
                save.adjust(i - 1, plus as i32 - minus as i32);
                let v = save.volume(i - 1);
                st.center(&format!("{:.0}%", v * 100.0), mid, y + 12.0, 16, CREAM);
                bar(mid - 36.0, y + 17.0, 72.0, 7.0, v, LIME2);
                continue;
            }
            3 => {
                if pressed { save.steady = minus }
                state(!save.steady)
            }
            4 => {
                if pressed { save.screen = plus }
                state(save.screen)
            }
            // Trình duyệt tự thoát toàn màn hình được nên không ghi nhớ trạng thái.
            _ => {
                if pressed { set_fullscreen(plus) }
                continue;
            }
        };
        st.center(now, mid, y + 18.0, 16, CREAM);
    }
    if *save != old { save.store() }
    st.center(t(("Mũi tên để chọn và chỉnh, hoặc bấm nút", "Arrow keys to pick and change, or use the buttons")), st.w / 2.0, 296.0, 16, fade(CREAM, 0.7));
    if st.button(t(GUIDE_KEY), Rect::new(st.w / 2.0 - 190.0, 306.0, 186.0, 30.0), true) { return Some(Pick::Guide) }
    st.button(t(("ĐÓNG (ESC)", "CLOSE (ESC)")), Rect::new(st.w / 2.0 + 4.0, 306.0, 186.0, 30.0), true).then_some(Pick::Back)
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

/// `screen` là lái theo hướng màn hình: nút ga và phanh thành lên và xuống.
pub fn draw_pads(st: &Stage, i: &Input, screen: bool) {
    for ((x, y, r), on) in PADS.into_iter().zip([i.left, i.right, i.brake, i.gas, i.horn]) {
        draw_circle(x, y, r, fade(INK, if on { 0.8 } else { 0.5 }));
        draw_circle_lines(x, y, r, 2.0, fade(if on { AMBER } else { CREAM }, 0.8));
    }
    for (k, side) in [(0, -1.0), (1, 1.0)] {
        let (x, y, _) = PADS[k];
        draw_triangle(vec2(x + side * 18.0, y), vec2(x - side * 12.0, y - 16.0), vec2(x - side * 12.0, y + 16.0), CREAM);
    }
    let [down, up] = if screen { [("XUỐNG", "DOWN"), ("LÊN", "UP")] } else { [("PHANH", "BRAKE"), ("GA", "GAS")] };
    for (k, s) in [(2, down), (3, up), (4, ("CÒI", "HORN"))] { st.center(t(s), PADS[k].0, PADS[k].1 + 5.0, 16, CREAM) }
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

    #[test]
    fn guide_lines_fit_the_panel_in_both_languages() {
        // Phông VT323 cỡ 16 rộng 6,4 điểm mỗi chữ; khung chữ rộng 416.
        for (_, (vi, en)) in GUIDE.iter().flat_map(|(_, lines)| lines.iter()) {
            for s in [vi, en] { assert!(s.chars().count() <= 65, "{s}") }
        }
    }
}
