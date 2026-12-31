mod game;
mod goals;
mod lang;
mod menu;
mod save;
use game::*;
use goals::{award, LESSON, MISSIONS};
use lang::{t, vnd};
use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::prelude::*;
use menu::Pick;
use pho::sim::*;
use pho::sound::{mute_without_device, play, Sounds};
use pho::view::*;
use save::Save;

/// Ghi nhận lúc cửa sổ hay tab mất tiêu điểm.
#[derive(Default)]
struct Away(bool);

impl miniquad::EventHandler for Away {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) {
        self.0 = true;
    }
}

#[macroquad::main(conf)]
async fn main() {
    let mut st = Stage::new(640, 360);
    let mut snd = Sounds::new().await;
    let mut save = Save::load();
    let mut g = Game::new(7, save.gear, 1);
    // Ca này chỉ làm nền cho menu, không hiện lời báo nhiệm vụ.
    g.toast.1 = 0.0;
    let mut record = false;
    // Các thành tích vừa mở ở ca mới xong.
    let mut medals = 0;
    let mut playing = st.demo();
    let mut cam_at = g.me.pos;
    let mut acc = 0.0;
    let mut pick = None;
    // Hàng đang chọn khi mở cài đặt; mở giữa ca thì ca tạm dừng.
    let mut settings: Option<usize> = None;
    let mut choosing = false;
    // Trang hướng dẫn đang mở, nằm trên mọi màn hình khác.
    let mut guide: Option<usize> = None;
    // Bật từ lần chạm đầu tiên, máy bàn không bao giờ thấy nút lái.
    let mut touch = false;
    let focus = register_input_subscriber();
    loop {
        touch |= !touches().is_empty();
        let idle = !playing || g.over();
        let mut away = Away::default();
        repeat_all_miniquad_input(&mut away, focus);
        if away.0 && !idle && !st.demo() { settings = settings.or(Some(0)) }
        let esc = is_key_pressed(KeyCode::Escape);
        lang::set(save.english);
        // Vào ca trong khung hình này: true là ca tập lái.
        let mut begin = None;
        if guide.is_some() {
            if esc || pick == Some(Pick::Back) { guide = None }
        } else if is_key_pressed(KeyCode::H) || pick == Some(Pick::Guide) {
            guide = Some(0);
        } else if choosing {
            if is_key_pressed(KeyCode::Enter) || pick == Some(Pick::Go) {
                begin = Some(false);
            } else if is_key_pressed(KeyCode::L) || pick == Some(Pick::Lesson) {
                begin = Some(true);
            } else if esc || pick == Some(Pick::Back) {
                choosing = false;
            }
        } else if esc || pick == Some(Pick::Settings) || settings.is_some() && pick == Some(Pick::Back) {
            settings = if settings.is_none() { Some(0) } else { None };
        } else if !idle && settings.is_none() && g.lesson.is_some() && (is_key_pressed(KeyCode::Enter) || pick == Some(Pick::Skip)) {
            save.learned = true;
            save.store();
            (playing, choosing) = (false, true);
        } else if idle && settings.is_none() {
            for (k, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].into_iter().enumerate() {
                if (is_key_pressed(key) || pick == Some(Pick::Buy(k))) && save.buy(k) { save.store() }
            }
            if is_key_pressed(KeyCode::T) || pick == Some(Pick::Medals) { guide = Some(menu::MEDAL_PAGE) }
            if is_key_pressed(KeyCode::Enter) || pick == Some(Pick::Start) {
                if save.learned { choosing = true } else { begin = Some(true) }
            }
        }
        if let Some(lesson) = begin {
            save.store();
            let seed = (get_time() * 1000.0) as u64;
            g = if lesson { Game::lesson(seed, save.gear) } else { Game::new(seed, save.gear, save.level) };
            cam_at = g.me.pos;
            (playing, choosing) = (true, false);
        }
        // Phím đang giữ: để vẽ nút cảm ứng, và để xe hiểu theo kiểu lái đã chọn.
        let keys = if st.demo() { g.bot() } else {
            let down = |a, b| is_key_down(a) || is_key_down(b);
            let pad = if touch { menu::pads(&st) } else { Input::default() };
            Input {
                gas: pad.gas || down(KeyCode::W, KeyCode::Up),
                brake: pad.brake || down(KeyCode::S, KeyCode::Down),
                left: pad.left || down(KeyCode::A, KeyCode::Left),
                right: pad.right || down(KeyCode::D, KeyCode::Right),
                horn: pad.horn || is_key_down(KeyCode::Space),
            }
        };
        let turned = save.screen && !st.demo();
        let (honk, fines, bumps) = (g.honk, g.fines, g.bumps);
        let running = playing && !g.over() && settings.is_none() && guide.is_none();
        if running {
            acc += get_frame_time().min(0.1);
            while acc >= DT {
                if turned { g.step(&g.by_screen(&keys)) } else { g.step(&keys) }
                acc -= DT;
            }
            if g.over() {
                if g.lesson.is_some() { save.learned = true } else {
                    record = save.finish(g.money, g.level);
                    medals = award(&mut save, &g);
                }
                if !st.demo() { save.store() }
            }
        }
        if g.honk > honk { play(&snd.horn, 0.35 * save.volume(0)) }
        if g.fines > fines { play(&snd.whistle, 0.5 * save.volume(0)) }
        if g.bumps > bumps { play(&snd.crash, (0.3 + 0.5 * g.jolt) * save.volume(0)) }
        snd.rain(if running { 0.2 * g.rain * save.volume(0) } else { 0.0 });
        let gas = if keys.gas { 0.25 } else { 0.0 };
        // Đang chỉnh âm lượng máy thì nổ máy cho nghe thử.
        let rev = if settings == Some(2) && guide.is_none() { Some(0.3) } else { running.then(|| gas + 0.75 * g.me.speed.abs() / VMAX) };
        snd.engine(rev, save.volume(1), get_frame_time());

        // Camera nhìn trước theo hướng chạy.
        cam_at = cam_at.lerp(g.me.pos + g.me.vel() * 0.8, (get_frame_time() * 3.0).min(1.0));
        let jolt = if save.steady { 0.0 } else { g.jolt };
        let shake = Vec2::from_angle(g.sim.time * 70.0) * jolt.powi(2) * 0.5;
        st.begin();
        let mut cam = Cam::new(&st, cam_at + shake, 10.0);
        cam.focus = Some(g.me.pos);
        let mut objs = vec![Obj::Bike(g.me, Look {
            shirt: rgb(0x18a558), bike: rgb(0xe9e4d4), helmet: rgb(0x18a558),
            cargo: g.orders.iter().any(|o| o.carrying).then_some(rgb(0x18a558)), rider: true,
        })];
        for c in &g.cops {
            objs.push(Obj::Cop(c.pos, (g.me.pos - c.pos).normalize_or_zero()));
        }
        let path = g.path();
        world(&cam, &g.sim, &path, tint(g.focus()), objs);
        rain(&st, g.sim.time, g.rain);
        st.ui();
        overlay(&st, &cam, &g, &path, touch);
        pick = None;
        if let Some(page) = &mut guide {
            pick = menu::guide(&st, &save, page);
        } else if let Some(row) = &mut settings {
            let horn = save.volume(0);
            pick = menu::settings(&st, &mut save, row);
            if save.volume(0) != horn { play(&snd.horn, 0.35 * save.volume(0)) }
        } else if choosing {
            pick = menu::levels(&st, &mut save);
        } else if !playing {
            pick = menu::title(&st, &save, touch);
        } else if g.over() {
            pick = menu::over(&st, &save, &g, record, medals);
        } else {
            if touch { menu::draw_pads(&st, &keys, save.screen) }
            if let Some(k) = g.lesson {
                let x = st.w / 2.0;
                st.tag(&format!("{} {}/{}", t(("TẬP LÁI", "LESSON")), k + 1, LESSON.len()), x, 262.0, 16, AMBER);
                st.tag(t(LESSON[k][if save.screen { 2 } else { touch as usize }]), x, 282.0, 16, CREAM);
                if st.button(t(("BỎ QUA (ENTER)", "SKIP (ENTER)")), Rect::new(x - 60.0, 306.0, 120.0, 28.0), true) { pick = Some(Pick::Skip) }
            }
            if st.button("II", Rect::new(st.w - 162.0, 6.0, 30.0, 26.0), true) { pick = Some(Pick::Settings) }
        }
        st.end().await;
    }
}

fn conf() -> Conf {
    mute_without_device();
    window("Shipper Sài Gòn")
}

/// Vàng là đi lấy, xanh là đi giao.
fn tint(o: &Order) -> Color {
    if o.carrying { LIME2 } else { AMBER }
}

/// Điểm cách đầu đường `far` mét.
fn along(path: &[Vec2], mut far: f32) -> Vec2 {
    for w in path.windows(2) {
        let len = w[0].distance(w[1]);
        if far < len { return w[0].lerp(w[1], far / len) }
        far -= len;
    }
    path[path.len() - 1]
}

fn overlay(st: &Stage, cam: &Cam, g: &Game, path: &[Vec2], touch: bool) {
    let main = g.focus();
    let col = tint(main);
    let pulse = (g.sim.time * 4.0).sin() * 0.4;
    let me = cam.p(g.me.pos, 1.0);
    let margin = Rect::new(20.0, 50.0, st.w - 40.0, st.h - 90.0);
    for o in &g.orders {
        let (at, c) = (o.target(), tint(o));
        cam.ring(at, REACH + pulse, c);
        cam.ring(at, REACH * 0.5 + pulse, fade(c, 0.6));
        let mark = cam.p(at, 2.5);
        if margin.contains(mark) { st.tag(o.name(), mark.x, mark.y - pulse * 4.0, 16, c) }
    }
    if !margin.contains(cam.p(main.target(), 2.5)) {
        // Mũi tên quanh xe chỉ hướng cần chạy trên đường, sắp tới ngã rẽ thì quay theo.
        let d = (cam.p(along(path, 14.0), 0.0) - cam.p(path[0], 0.0)).normalize_or_zero();
        let tip = me + d * 48.0;
        let n = right(d) * 7.0;
        draw_triangle(tip + d * 20.0, tip + n * 1.4 - d * 2.0, tip - n * 1.4 - d * 2.0, INK);
        draw_triangle(tip + d * 16.0, tip + n, tip - n, col);
        // Nhãn nằm phía ngược lại để không che đầu mũi tên.
        let y = tip.y + if d.y > 0.0 { -18.0 } else { 26.0 };
        st.tag(&format!("{:.0}m", length(path)), tip.x, y, 16, col);
    }
    if g.honk > 0.0 { st.center(t(("BÍP BÍP!", "BEEP BEEP!")), me.x, me.y - 22.0, 16, AMBER) }

    let verb = |o: &Order| t(if o.carrying { ("GIAO CHO", "DELIVER") } else { ("LẤY MÓN", "PICK UP") });
    panel(6.0, 6.0, 216.0, 54.0);
    st.text(verb(main), 12.0, 19.0, 16, col);
    st.text(main.name(), 72.0, 19.0, 16, CREAM);
    st.text(&format!("{}  {} {}", t(main.dish), t(("công", "pay")), vnd(main.pay)), 12.0, 33.0, 16, CREAM);
    let left = main.left / main.limit;
    bar(12.0, 40.0, 204.0, 5.0, left, if left > 0.3 { LIME2 } else { RED2 });
    bar(12.0, 50.0, 204.0, 5.0, main.food, rgb(0xe08a2c));
    // Các đơn còn lại, mỗi đơn một dòng.
    for (i, o) in g.orders.iter().filter(|o| !std::ptr::eq(*o, main)).enumerate() {
        let y = 62.0 + i as f32 * 18.0;
        panel(6.0, y, 216.0, 16.0);
        st.text(verb(o), 12.0, y + 12.0, 16, tint(o));
        st.text(o.name(), 72.0, y + 12.0, 16, CREAM);
        st.text(&format!("{:.0}s", o.left), 190.0, y + 12.0, 16, if o.left / o.limit > 0.3 { CREAM } else { RED2 });
    }

    if g.lesson.is_none() {
        let (name, goal, _) = MISSIONS[g.mission];
        let y = 62.0 + (g.orders.len() - 1) as f32 * 18.0;
        panel(6.0, y, 216.0, 16.0);
        let (now, c) = if g.mission_done { (t(("XONG", "DONE")).into(), LIME2) } else { (format!("{}/{goal}", g.runs[g.mission]), CREAM) };
        st.text(t(name), 12.0, y + 12.0, 16, c);
        st.text(&now, 190.0, y + 12.0, 16, c);
    }

    let money = vnd(g.money);
    panel(st.w - 126.0, 6.0, 120.0, 38.0);
    st.text(&money, st.w - 120.0, 21.0, 16, AMBER);
    let s = g.left.max(0.0) as i32;
    st.text(&format!("{}:{:02}   {:.0} km/h", s / 60, s % 60, g.me.speed.abs() * 3.6), st.w - 120.0, 37.0, 16, CREAM);

    if g.toast.1 > 0.0 { st.tag(&g.toast.0, st.w / 2.0, 114.0, 16, g.toast.2) }
    if g.held > 0.0 { st.tag(&format!("{}... {:.0}", t(("CSGT ĐANG GHI PHẠT", "GETTING A TICKET")), g.held.ceil()), st.w / 2.0, 134.0, 16, RED2) }
    minimap(st, g, path, touch);
}

/// Bản đồ nhỏ xoay cùng hướng với cảnh, nên rẽ bên nào trên bản đồ là rẽ bên đó trên màn hình.
fn minimap(st: &Stage, g: &Game, path: &[Vec2], touch: bool) {
    let map = &g.sim.map;
    let k = 0.4;
    let (w, h) = ((map.nx - 1) as f32 * S * k, (map.ny - 1) as f32 * S * k);
    let size = vec2(w + h, (w + h) / 2.0);
    // Có nút ga ở góc dưới thì bản đồ dời lên dưới bảng tiền.
    let o = vec2(st.w - size.x - 16.0, if touch { 58.0 } else { st.h - size.y - 16.0 });
    let at = |p: Vec2| (o + vec2(h + (p.x - p.y) * k, (p.x + p.y) * k * 0.5)).round();
    let line = |a: Vec2, b: Vec2, t: f32, c: Color| {
        let (a, b) = (at(a), at(b));
        draw_line(a.x, a.y, b.x, b.y, t, c);
    };
    panel(o.x - 8.0, o.y - 8.0, size.x + 16.0, size.y + 16.0);
    for e in map.open_edges() {
        let (a, b) = map.ends(e);
        line(map.pos(a), map.pos(b), 3.0, if map.edges[e].low && g.sim.flood > 0.2 { BLUE2 } else { rgb(0x6d6a78) });
    }
    for w in path.windows(2) { line(w[0], w[1], 3.0, tint(g.focus())) }
    for c in &g.cops {
        let p = at(c.pos);
        draw_rectangle(p.x - 3.0, p.y - 3.0, 6.0, 6.0, CREAM);
        draw_rectangle(p.x - 2.0, p.y - 2.0, 4.0, 4.0, RED2);
    }
    for t in &g.orders {
        let p = at(t.target());
        let r = if std::ptr::eq(t, g.focus()) { 5.0 + (g.sim.time * 4.0).sin() } else { 3.0 };
        draw_circle(p.x, p.y, r + 1.0, INK);
        draw_circle(p.x, p.y, r, tint(t));
    }
    let p = at(g.me.pos);
    let d = (at(g.me.pos + g.me.dir() * 50.0) - p).normalize_or_zero();
    for (r, c) in [(1.5, INK), (1.0, WHITE)] {
        draw_triangle(p + d * 7.0 * r, p + (right(d) * 4.0 - d * 4.0) * r, p - (right(d) * 4.0 + d * 4.0) * r, c);
    }
}
