mod game;
mod save;
use game::*;
use macroquad::prelude::*;
use pho::sim::*;
use pho::sound::{mute_without_device, play, Sounds};
use pho::view::*;
use save::Save;

fn vnd(v: i32) -> String {
    format!("{v}.000đ")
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
    loop {
        let start = is_key_pressed(KeyCode::Enter);
        if start && (!playing || g.over()) {
            g = Game::new((get_time() * 1000.0) as u64, save.gear);
            cam_at = g.me.pos;
            playing = true;
        }
        if !playing || g.over() {
            for (k, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].into_iter().enumerate() {
                if is_key_pressed(key) && save.buy(k) { save.store() }
            }
        }
        let input = if st.demo() { g.bot() } else {
            let down = |a, b| is_key_down(a) || is_key_down(b);
            Input {
                gas: down(KeyCode::W, KeyCode::Up),
                brake: down(KeyCode::S, KeyCode::Down),
                left: down(KeyCode::A, KeyCode::Left),
                right: down(KeyCode::D, KeyCode::Right),
                horn: is_key_down(KeyCode::Space),
            }
        };
        let (honk, fines) = (g.honk, g.fines);
        let running = playing && !g.over();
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
        if g.honk > honk { play(&snd.horn, 0.35) }
        if g.fines > fines { play(&snd.whistle, 0.5) }
        let gas = if input.gas { 0.25 } else { 0.0 };
        snd.engine(running.then(|| gas + 0.75 * g.me.speed.abs() / VMAX), get_frame_time());

        // Camera nhìn trước theo hướng chạy.
        cam_at = cam_at.lerp(g.me.pos + g.me.vel() * 0.8, (get_frame_time() * 3.0).min(1.0));
        let shake = Vec2::from_angle(g.sim.time * 70.0) * g.jolt.powi(2) * 0.5;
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
        overlay(&st, &cam, &g);
        if !playing {
            let mut lines = vec![
                "Nhận món, giao cho khách trước khi nguội.".into(),
                "W/S ga, phanh    A/D bẻ lái    SPACE bấm còi".into(),
                "Leo lề, vượt đỏ, ngược chiều: nhanh hơn thật,".into(),
                "nhưng CSGT thấy là phạt 150.000đ.".into(),
                "Tông xe làm hỏng món, khách trừ tiền.".into(),
                format!("Kỷ lục một ca: {}", vnd(save.best)),
            ];
            lines.extend(shop(&save));
            lines.push("ENTER để bắt đầu ca 5 phút".into());
            st.card("SHIPPER SÀI GÒN", &lines);
        } else if g.over() {
            let mut lines = vec![
                if record { format!("KỶ LỤC MỚI: {}!", vnd(g.money)) } else {
                    format!("Thu nhập: {}   (cao nhất: {})", vnd(g.money), vnd(save.best))
                },
                format!("Giao xong {} đơn, trễ {} đơn", g.done, g.failed),
                format!("Bị phạt {} lần, va quẹt {} lần", g.fines, g.bumps),
            ];
            lines.extend(shop(&save));
            lines.push("ENTER để chạy ca mới".into());
            st.card("HẾT CA", &lines);
        }
        st.end().await;
    }
}

/// Các dòng tiệm sửa xe trên màn hình giữa hai ca.
fn shop(save: &Save) -> Vec<String> {
    let mut v = vec![format!("--- TIỆM SỬA XE, tiền dành dụm {} ---", vnd(save.purse))];
    for (k, (name, effect)) in UPGRADES.iter().enumerate() {
        let price = save.price(k).map_or("đã hết cấp".into(), vnd);
        v.push(format!("[{}] {name} cấp {}: {price}, {effect}", k + 1, save.gear[k]));
    }
    v
}

fn conf() -> Conf {
    mute_without_device();
    window("Shipper Sài Gòn")
}

fn overlay(st: &Stage, cam: &Cam, g: &Game) {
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
    minimap(st, g, t, col);
}

fn minimap(st: &Stage, g: &Game, target: Vec2, col: Color) {
    let map = &g.sim.map;
    let k = 0.4;
    let size = vec2(map.nx as f32 - 1.0, map.ny as f32 - 1.0) * S * k;
    let o = vec2(st.w - size.x - 16.0, st.h - size.y - 16.0);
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
