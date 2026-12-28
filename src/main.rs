mod game;
mod menu;
mod save;
use game::*;
use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::prelude::*;
use menu::Pick;
use pho::sim::*;
use pho::sound::{mute_without_device, play, Sounds};
use pho::view::*;
use save::Save;

fn vnd(v: i32) -> String {
    format!("{v}.000đ")
}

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
    let mut g = Game::new(7, save.gear);
    let mut record = false;
    let mut playing = st.demo();
    let mut cam_at = g.me.pos;
    let mut acc = 0.0;
    let mut pick = None;
    // Hàng đang chọn khi mở cài đặt; mở giữa ca thì ca tạm dừng.
    let mut settings: Option<usize> = None;
    // Bật từ lần chạm đầu tiên, máy bàn không bao giờ thấy nút lái.
    let mut touch = false;
    let focus = register_input_subscriber();
    loop {
        touch |= !touches().is_empty();
        let idle = !playing || g.over();
        let mut away = Away::default();
        repeat_all_miniquad_input(&mut away, focus);
        if away.0 && !idle && !st.demo() { settings = settings.or(Some(0)) }
        if is_key_pressed(KeyCode::Escape) || pick == Some(Pick::Settings) {
            settings = if settings.is_none() { Some(0) } else { None };
        } else if idle && settings.is_none() {
            for (k, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].into_iter().enumerate() {
                if (is_key_pressed(key) || pick == Some(Pick::Buy(k))) && save.buy(k) { save.store() }
            }
            if is_key_pressed(KeyCode::Enter) || pick == Some(Pick::Start) {
                g = Game::new((get_time() * 1000.0) as u64, save.gear);
                cam_at = g.me.pos;
                playing = true;
            }
        }
        let input = if st.demo() { g.bot() } else {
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
        let (honk, fines) = (g.honk, g.fines);
        let running = playing && !g.over() && settings.is_none();
        if running {
            acc += get_frame_time().min(0.1);
            while acc >= DT {
                g.step(&input);
                acc -= DT;
            }
            if g.over() {
                record = save.finish(g.money);
                if !st.demo() { save.store() }
            }
        }
        if g.honk > honk { play(&snd.horn, 0.35 * save.volume(0)) }
        if g.fines > fines { play(&snd.whistle, 0.5 * save.volume(0)) }
        let gas = if input.gas { 0.25 } else { 0.0 };
        snd.engine(running.then(|| gas + 0.75 * g.me.speed.abs() / VMAX), save.volume(1), get_frame_time());

        // Camera nhìn trước theo hướng chạy.
        cam_at = cam_at.lerp(g.me.pos + g.me.vel() * 0.8, (get_frame_time() * 3.0).min(1.0));
        let jolt = if save.steady { 0.0 } else { g.jolt };
        let shake = Vec2::from_angle(g.sim.time * 70.0) * jolt.powi(2) * 0.5;
        st.begin();
        let mut cam = Cam::new(&st, cam_at + shake, 12.0);
        cam.focus = Some(g.me.pos);
        let mut objs = vec![Obj::Bike(g.me, Look {
            shirt: rgb(0x18a558), bike: rgb(0xe9e4d4), helmet: rgb(0x18a558),
            cargo: g.carrying.then_some(rgb(0x18a558)), rider: true,
        })];
        for c in &g.cops {
            objs.push(Obj::Cop(c.pos, (g.me.pos - c.pos).normalize_or_zero()));
        }
        world(&cam, &g.sim, objs);
        rain(&st, g.sim.time, g.rain);
        overlay(&st, &cam, &g, touch);
        pick = None;
        if let Some(row) = &mut settings {
            if menu::settings(&st, &mut save, row) { settings = None }
        } else if !playing {
            pick = menu::title(&st, &save, touch);
        } else if g.over() {
            pick = menu::over(&st, &save, &g, record);
        } else {
            if touch { menu::draw_pads(&st, &input) }
            if st.button("II", Rect::new(st.w - 162.0, 6.0, 30.0, 26.0), true) { pick = Some(Pick::Settings) }
        }
        st.end().await;
    }
}

fn conf() -> Conf {
    mute_without_device();
    window("Shipper Sài Gòn")
}

fn overlay(st: &Stage, cam: &Cam, g: &Game, touch: bool) {
    let t = g.target();
    let col = if g.carrying { LIME2 } else { AMBER };
    let pulse = (g.sim.time * 4.0).sin() * 0.4;
    cam.ring(t, REACH + pulse, col);
    cam.ring(t, REACH * 0.5 + pulse, fade(col, 0.6));
    let name = if g.carrying { g.order.customer } else { g.order.shop };
    let (me, mark) = (cam.p(g.me.pos, 1.0), cam.p(t, 2.5));
    let margin = Rect::new(20.0, 50.0, st.w - 40.0, st.h - 90.0);
    if margin.contains(mark) {
        st.tag(name, mark.x, mark.y - (pulse * 4.0), 16, col);
    } else {
        // Mũi tên quanh xe chỉ về điểm đến ngoài màn hình.
        let d = (cam.p(t, 0.0) - cam.p(g.me.pos, 0.0)).normalize_or_zero();
        let tip = me + d * 48.0;
        let n = vec2(-d.y, d.x) * 7.0;
        draw_triangle(tip + d * 14.0, tip + n * 1.3, tip - n * 1.3, INK);
        draw_triangle(tip + d * 11.0, tip + n, tip - n, col);
        st.tag(&format!("{:.0}m", t.distance(g.me.pos)), tip.x, tip.y + 20.0, 16, col);
    }
    if g.honk > 0.0 { st.center("BÍP BÍP!", me.x, me.y - 22.0, 16, AMBER) }

    panel(6.0, 6.0, 216.0, 54.0);
    st.text(if g.carrying { "GIAO CHO" } else { "LẤY MÓN" }, 12.0, 19.0, 16, col);
    st.text(name, 72.0, 19.0, 16, CREAM);
    st.text(&format!("{}  công {}", g.order.dish, vnd(g.order.pay)), 12.0, 33.0, 16, CREAM);
    let left = g.order.left / g.order.limit;
    bar(12.0, 40.0, 204.0, 5.0, left, if left > 0.3 { LIME2 } else { RED2 });
    bar(12.0, 50.0, 204.0, 5.0, g.order.food, rgb(0xe08a2c));

    let money = vnd(g.money);
    panel(st.w - 126.0, 6.0, 120.0, 38.0);
    st.text(&money, st.w - 120.0, 21.0, 16, AMBER);
    let s = g.left.max(0.0) as i32;
    st.text(&format!("{}:{:02}   {:.0} km/h", s / 60, s % 60, g.me.speed.abs() * 3.6), st.w - 120.0, 37.0, 16, CREAM);

    if g.toast.1 > 0.0 { st.tag(&g.toast.0, st.w / 2.0, 88.0, 16, g.toast.2) }
    if g.held > 0.0 { st.tag(&format!("CSGT ĐANG GHI PHẠT... {:.0}", g.held.ceil()), st.w / 2.0, 110.0, 16, RED2) }
    minimap(st, g, t, col, touch);
}

fn minimap(st: &Stage, g: &Game, target: Vec2, col: Color, touch: bool) {
    let map = &g.sim.map;
    let k = 0.4;
    let size = vec2(map.nx as f32 - 1.0, map.ny as f32 - 1.0) * S * k;
    // Có nút ga ở góc dưới thì bản đồ dời lên dưới bảng tiền.
    let o = vec2(st.w - size.x - 16.0, if touch { 58.0 } else { st.h - size.y - 16.0 });
    panel(o.x - 8.0, o.y - 8.0, size.x + 16.0, size.y + 16.0);
    for e in map.open_edges() {
        let (a, b) = map.ends(e);
        let (a, b) = (o + map.pos(a) * k, o + map.pos(b) * k);
        draw_line(a.x, a.y, b.x, b.y, 3.0, if map.edges[e].low && g.sim.flood > 0.2 { rgb(0x4aa3d8) } else { rgb(0x6d6a78) });
    }
    let dot = |p: Vec2, c: Color| draw_rectangle((o.x + p.x * k).round() - 2.0, (o.y + p.y * k).round() - 2.0, 5.0, 5.0, c);
    for c in &g.cops { dot(c.pos, rgb(0xe8cf90)) }
    dot(target, col);
    let p = o + g.me.pos * k;
    let d = g.me.dir();
    draw_triangle(p + d * 5.0, p + right(d) * 3.0 - d * 3.0, p - right(d) * 3.0 - d * 3.0, WHITE);
}
