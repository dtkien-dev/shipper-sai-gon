//! Vẽ pixel art isometric bằng code: cảnh phố lên một canvas nhỏ rồi phóng to không làm mờ,
//! chữ và bảng nút vẽ sau, thẳng ở độ phân giải thật của màn hình cho nét.
//! Xe được dựng từ khối 3D đơn giản nên xoay được mọi hướng, nghiêng và bẻ lái không cần sprite.
use crate::sim::*;
use macroquad::prelude::*;

pub const INK: Color = Color::new(0.09, 0.08, 0.13, 1.0);
pub const AMBER: Color = Color::new(1.0, 0.8, 0.25, 1.0);
pub const RED2: Color = Color::new(0.92, 0.27, 0.24, 1.0);
pub const LIME2: Color = Color::new(0.4, 0.86, 0.42, 1.0);
pub const BLUE2: Color = Color::new(0.29, 0.64, 0.85, 1.0);
pub const CREAM: Color = Color::new(1.0, 0.96, 0.85, 1.0);
pub const WATER: Color = Color::new(0.42, 0.5, 0.5, 1.0);

pub fn rgb(h: u32) -> Color {
    Color::from_rgba((h >> 16) as u8, (h >> 8) as u8, h as u8, 255)
}
pub fn shade(c: Color, f: f32) -> Color {
    Color::new(c.r * f, c.g * f, c.b * f, c.a)
}
pub fn fade(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

pub fn window(title: &str) -> Conf {
    Conf { window_title: title.into(), window_width: 1280, window_height: 720, high_dpi: true, ..Default::default() }
}

/// Canvas độ phân giải thấp, phông chữ và chế độ tự chơi để chụp ảnh.
pub struct Stage {
    rt: RenderTarget,
    font: Font,
    pub w: f32,
    pub h: f32,
    /// PHO_DEMO="giây:ảnh.png": bot tự chơi, chụp cửa sổ rồi thoát.
    demo: Option<(f32, String)>,
}

impl Stage {
    pub fn new(w: u32, h: u32) -> Self {
        let rt = render_target(w, h);
        rt.texture.set_filter(FilterMode::Nearest);
        let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/VT323-Regular.ttf")).expect("phông VT323");
        font.set_filter(FilterMode::Nearest);
        let demo = std::env::var("PHO_DEMO").ok().and_then(|s| {
            let (t, p) = s.split_once(':')?;
            Some((t.parse().ok()?, p.to_string()))
        });
        Stage { rt, font, w: w as f32, h: h as f32, demo }
    }
    pub fn demo(&self) -> bool {
        self.demo.is_some()
    }
    pub fn begin(&self) {
        set_camera(&Camera2D {
            zoom: vec2(2.0 / self.w, 2.0 / self.h),
            target: vec2(self.w, self.h) / 2.0,
            render_target: Some(self.rt.clone()),
            ..Default::default()
        });
    }
    fn fit(&self) -> (f32, Vec2) {
        let s = (screen_width() / self.w).min(screen_height() / self.h);
        (s, (vec2(screen_width(), screen_height()) - vec2(self.w, self.h) * s) / 2.0)
    }
    /// Đổi điểm trên cửa sổ thành điểm trên canvas.
    pub fn point(&self, p: Vec2) -> Vec2 {
        let (s, o) = self.fit();
        (p - o) / s
    }
    pub fn mouse(&self) -> Vec2 {
        self.point(mouse_position().into())
    }
    /// Phóng cảnh vừa vẽ lên cửa sổ; từ đây tới end() vẽ thẳng lên cửa sổ, tọa độ vẫn theo canvas.
    pub fn ui(&self) {
        set_default_camera();
        clear_background(BLACK);
        let (s, o) = self.fit();
        let px = |v: f32| (v * screen_dpi_scale()).round() as i32;
        set_camera(&Camera2D {
            zoom: vec2(2.0 / self.w, 2.0 / self.h),
            target: vec2(self.w, self.h) / 2.0,
            viewport: Some((px(o.x), px(o.y), px(self.w * s), px(self.h * s))),
            ..Default::default()
        });
        draw_texture_ex(&self.rt.texture, 0.0, 0.0, WHITE, DrawTextureParams {
            dest_size: Some(vec2(self.w, self.h)),
            ..Default::default()
        });
    }
    pub async fn end(&mut self) {
        if let Some((t, path)) = &self.demo {
            if get_time() as f32 > *t {
                // Chụp đúng thứ người chơi thấy trên cửa sổ.
                unsafe { get_internal_gl().flush() };
                get_screen_data().export_png(path);
                std::process::exit(0);
            }
        }
        next_frame().await;
    }

    /// Cỡ chữ thật trên cửa sổ và hệ số đưa về tọa độ canvas, để chữ không bị phóng to thành mờ.
    fn sharp(&self, size: u16) -> (u16, f32) {
        let s = self.fit().0;
        ((size as f32 * s).round().max(1.0) as u16, 1.0 / s)
    }
    pub fn text(&self, s: &str, x: f32, y: f32, size: u16, c: Color) {
        let (font_size, font_scale) = self.sharp(size);
        // Đặt chữ đúng vào điểm ảnh thật, lệch nửa điểm là nhòe.
        let px = screen_dpi_scale() / font_scale;
        let snap = |v: f32| (v * px).round() / px;
        for (d, col) in [(1.0, fade(INK, c.a)), (0.0, c)] {
            draw_text_ex(s, snap(x + d), snap(y + d), TextParams {
                font: Some(&self.font), font_size, font_scale, color: col, ..Default::default()
            });
        }
    }
    pub fn width(&self, s: &str, size: u16) -> f32 {
        let (size, scale) = self.sharp(size);
        measure_text(s, Some(&self.font), size, scale).width
    }
    pub fn center(&self, s: &str, x: f32, y: f32, size: u16, c: Color) {
        self.text(s, x - self.width(s, size) / 2.0, y, size, c);
    }
    /// Nhãn nền tối, canh giữa tại x.
    pub fn tag(&self, s: &str, x: f32, y: f32, size: u16, c: Color) {
        let w = self.width(s, size) + 8.0;
        panel(x - w / 2.0, y - size as f32 * 0.75, w, size as f32);
        self.center(s, x, y, size, c);
    }
    /// Nút bấm được bằng chuột hay ngón tay; true đúng khung hình vừa bấm. Nút tắt thì mờ và không nhận.
    pub fn button(&self, s: &str, r: Rect, on: bool) -> bool {
        let hover = on && r.contains(self.mouse());
        draw_rectangle(r.x, r.y, r.w, r.h, if hover { rgb(0x4a4560) } else { rgb(0x322e42) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, fade(AMBER, if on { 0.8 } else { 0.2 }));
        self.center(s, r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.0, 16, fade(CREAM, if on { 1.0 } else { 0.5 }));
        hover && is_mouse_button_pressed(MouseButton::Left)
    }
}

pub fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x.round(), y.round(), w.round(), h.round(), fade(INK, 0.85));
}
pub fn bar(x: f32, y: f32, w: f32, h: f32, v: f32, c: Color) {
    draw_rectangle(x - 1.0, y - 1.0, w + 2.0, h + 2.0, INK);
    draw_rectangle(x, y, (w * v.clamp(0.0, 1.0)).round(), h, c);
}

#[derive(Clone, Copy)]
pub struct Look {
    pub shirt: Color,
    pub bike: Color,
    pub helmet: Color,
    pub cargo: Option<Color>,
    pub rider: bool,
}

impl Look {
    pub fn from_seed(s: u32) -> Self {
        let pick = |v: &[u32], k: u32| rgb(v[(s >> k) as usize % v.len()]);
        let mut l = Look {
            shirt: pick(&[0xd9628a, 0x3f8f78, 0x7fa8d8, 0xe8e2d0, 0x8a5fa8, 0xc9853f, 0x4a5a78, 0xb8433c], 0),
            bike: pick(&[0xb02a2e, 0x2c3a5e, 0xd8d8d8, 0x2a2a30, 0x4fb3a5, 0xd9b13b, 0x7a4a2e, 0x5a6b7a], 4),
            helmet: pick(&[0x4fc0aa, 0xe8dcc0, 0xb8323a, 0x33416b, 0xe8e8e8, 0xe39ab0], 8),
            cargo: None,
            rider: true,
        };
        // Một phần tư dòng xe là tài xế công nghệ.
        if (s >> 16) % 4 == 0 {
            let c = rgb([0xf0802c, 0x2f9fd8, 0x9b59d0, 0xe04848][(s >> 20) as usize % 4]);
            (l.shirt, l.helmet, l.cargo) = (c, c, Some(c));
        }
        l
    }
}

/// Phép chiếu 2:1. `k` là số pixel mỗi mét theo trục.
#[derive(Clone, Copy)]
pub struct Cam {
    pub at: Vec2,
    pub k: f32,
    pub w: f32,
    pub h: f32,
    /// Vật che điểm này (người chơi) sẽ được vẽ mờ.
    pub focus: Option<Vec2>,
}

impl Cam {
    pub fn new(st: &Stage, at: Vec2, k: f32) -> Self {
        Cam { at, k, w: st.w, h: st.h, focus: None }
    }
    pub fn p(&self, w: Vec2, z: f32) -> Vec2 {
        let f = |v: Vec2| vec2((v.x - v.y) * self.k, (v.x + v.y) * self.k * 0.5);
        (f(w) - f(self.at).round() - vec2(0.0, z * self.k * 1.1) + vec2(self.w, self.h) / 2.0).round()
    }
    pub fn sees(&self, w: Vec2, margin: f32) -> bool {
        let s = self.p(w, 0.0);
        let m = margin * self.k;
        s.x > -m && s.y > -m && s.x < self.w + m && s.y < self.h + m
    }
    fn poly(&self, pts: [Vec2; 4], c: Color) {
        let lo = pts[0].min(pts[1]).min(pts[2]).min(pts[3]);
        let hi = pts[0].max(pts[1]).max(pts[2]).max(pts[3]);
        if hi.x < 0.0 || hi.y < 0.0 || lo.x > self.w || lo.y > self.h { return }
        draw_triangle(pts[0], pts[1], pts[2], c);
        draw_triangle(pts[0], pts[2], pts[3], c);
    }
    /// Hình chữ nhật trên mặt đất.
    pub fn flat(&self, a: Vec2, b: Vec2, z: f32, c: Color) {
        self.poly([self.p(a, z), self.p(vec2(b.x, a.y), z), self.p(b, z), self.p(vec2(a.x, b.y), z)], c);
    }
    /// Dải dọc theo hướng d: từ s0 tới s1, lệch ngang từ l0 tới l1.
    pub fn strip(&self, o: Vec2, d: Vec2, s: (f32, f32), l: (f32, f32), c: Color) {
        let r = right(d);
        let q = |s: f32, l: f32| self.p(o + d * s + r * l, 0.0);
        self.poly([q(s.0, l.0), q(s.1, l.0), q(s.1, l.1), q(s.0, l.1)], c);
    }
    fn wall(&self, a: Vec2, b: Vec2, z: (f32, f32), c: Color) {
        self.poly([self.p(a, z.0), self.p(b, z.0), self.p(b, z.1), self.p(a, z.1)], c);
    }
    pub fn ring(&self, at: Vec2, r: f32, c: Color) {
        for i in 0..24 {
            let q = |i: i32| self.p(at + Vec2::from_angle(i as f32 / 24.0 * std::f32::consts::TAU) * r, 0.0);
            let (a, b) = (q(i), q(i + 1));
            draw_line(a.x, a.y, b.x, b.y, 2.0, c);
        }
    }
    fn blob(&self, at: Vec2, rx: f32, c: Color) {
        let p = self.p(at, 0.0);
        draw_ellipse(p.x, p.y, rx * self.k, rx * self.k * 0.5, 0.0, c);
    }
}

pub enum Obj {
    Bike(Bike, Look),
    Tree(Vec2, u32),
    Lot(Vec2, f32, u32),
    Cop(Vec2, Vec2),
    Person(Vec2, Color),
    Cart(Vec2),
    /// Đèn tín hiệu cho hướng đi.
    Lamp(Vec2, Color),
    Post(Vec2),
}

impl Obj {
    fn key(&self) -> f32 {
        let p = match self {
            Obj::Bike(b, _) => b.pos,
            Obj::Lot(c, ..) => *c,
            Obj::Tree(p, _) | Obj::Cop(p, _) | Obj::Person(p, _) | Obj::Cart(p) | Obj::Lamp(p, _) | Obj::Post(p) => *p,
        };
        p.x + p.y
    }
}

/// Vẽ cả thế giới: mặt đất, đường dẫn, cảnh, dòng xe, cùng các vật thể riêng của game.
pub fn world(cam: &Cam, sim: &Sim, path: &[Vec2], col: Color, mut objs: Vec<Obj>) {
    ground(cam, sim);
    guide(cam, path, col);
    scenery(cam, &sim.map, &mut objs);
    for (n, node) in sim.map.nodes.iter().enumerate() {
        let c = sim.map.pos(n);
        if !matches!(node.control, Control::Timed(_)) || !cam.sees(c, 14.0) { continue }
        for (p, d) in sim.map.lamps(n) {
            let col = if sim.map.may_go(n, d, sim.time) { LIME2 } else { RED2 };
            objs.push(Obj::Lamp(p, col));
        }
    }
    objs.extend(sim.agents.iter().filter(|a| cam.sees(a.bike.pos, 2.0)).map(|a| Obj::Bike(a.bike, Look::from_seed(a.look))));
    objs.sort_by(|a, b| a.key().total_cmp(&b.key()));
    for o in &objs {
        match o {
            Obj::Bike(b, l) => {
                bike(cam, b, l);
                // Nước ngập ngang bánh, xe chạy thì rẽ sóng về phía sau.
                let deep = sim.water(b.pos);
                if deep > 0.0 {
                    cam.blob(b.pos, 1.0, fade(WATER, 0.55 * deep));
                    let foam = fade(CREAM, deep * (b.speed.abs() / 6.0).min(0.7));
                    for side in [-1.0, 1.0] {
                        let q = |back: f32, out: f32| cam.p(b.pos - b.dir() * back + right(b.dir()) * side * out, 0.0);
                        let (a, c) = (q(-0.7, 0.2), q(1.6, 1.1));
                        draw_line(a.x, a.y, c.x, c.y, 1.0, foam);
                    }
                }
            }
            Obj::Tree(p, s) => tree(cam, *p, *s),
            Obj::Lot(c, w, s) => lot(cam, *c, *w, *s),
            Obj::Cop(p, d) => cop(cam, *p, *d),
            Obj::Person(p, c) => person(cam, *p, *c),
            Obj::Cart(p) => cart(cam, *p),
            Obj::Lamp(p, c) => lamp(cam, *p, *c),
            Obj::Post(p) => post(cam, *p),
        }
    }
}

fn ground(cam: &Cam, sim: &Sim) {
    let map = &sim.map;
    let (walk, joint, road) = (rgb(0x8d8078), rgb(0x776a66), rgb(0x3b3a47));
    clear_background(rgb(0x4f6b3c));
    let fine = cam.k >= 8.0;
    let edges: Vec<(usize, Vec2, Vec2)> = map.open_edges()
        .map(|e| { let (a, b) = map.ends(e); (e, map.pos(a), (map.pos(b) - map.pos(a)) / S) })
        .collect();
    let nodes: Vec<(usize, Vec2)> = (0..map.nodes.len())
        .filter(|&n| !map.neighbors(n).is_empty())
        .map(|n| (n, map.pos(n)))
        .collect();
    let w = HW + SW;
    for &(_, o, d) in &edges { cam.strip(o, d, (0.0, S), (-w, w), walk) }
    for &(_, c) in &nodes { cam.flat(c - w, c + w, 0.0, walk) }
    if fine {
        for &(_, o, d) in &edges {
            for i in 0..S as i32 {
                let s = i as f32;
                if !cam.sees(o + d * s, 12.0) { continue }
                for side in [-1.0, 1.0] {
                    cam.strip(o, d, (s, s + 0.1), (side * HW, side * w), joint);
                    if hash(i, o.x as i32 + side as i32, o.y as i32) % 4 == 0 {
                        cam.strip(o, d, (s + 0.1, s + 1.0), (side * (HW + 1.0), side * (HW + 2.0)), shade(walk, 0.93));
                    }
                }
            }
            for l in [1.0, 2.0, 3.0] {
                for side in [-1.0, 1.0] {
                    cam.strip(o, d, (0.0, S), (side * (HW + l), side * (HW + l + 0.1)), joint);
                }
            }
        }
    }
    // Bó vỉa rồi tới lòng đường.
    for (g, c) in [(0.3, rgb(0xb5aca0)), (0.0, road)] {
        for &(_, o, d) in &edges { cam.strip(o, d, (0.0, S), (-HW - g, HW + g), c) }
        for &(_, c0) in &nodes { cam.flat(c0 - HW - g, c0 + HW + g, 0.0, c) }
    }
    // Ngã tư ở rìa hoặc đường cụt: vá lại vỉa hè phía không có đường.
    for &(n, c) in &nodes {
        for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            if !map.neighbors(n).iter().any(|&m| (map.pos(m) - c).dot(d) > 1.0) {
                cam.strip(c, d, (HW, HW + 0.3), (-HW, HW), rgb(0xb5aca0));
                cam.strip(c, d, (HW + 0.3, w), (-w, w), walk);
            }
        }
    }
    let paint = rgb(0xd8d4c4);
    for &(e, o, d) in &edges {
        if fine {
            // Vệt nhựa vá và lá vàng cho mặt đường đỡ phẳng.
            for i in 0..(S / 2.0) as i32 {
                let h = hash(i, o.x as i32 * 3 + d.x as i32, o.y as i32);
                let s = i as f32 * 2.0;
                if !cam.sees(o + d * s, 8.0) { continue }
                let l = (h % 90) as f32 / 10.0 - 4.5;
                cam.strip(o, d, (s, s + 1.0 + (h >> 8 & 3) as f32 * 0.5), (l, l + 0.9), rgb(0x34333f));
                let p = cam.p(o + d * (s + 1.3) + right(d) * ((h >> 12) % 160) as f32 * 0.1 - right(d) * 8.0, 0.0);
                draw_rectangle(p.x, p.y, 2.0, 1.0, rgb(0xd9a53a));
            }
        }
        for i in 0..8 {
            let s = STOP + 1.0 + i as f32 * 4.0;
            for l in [-2.5, 2.5] { cam.strip(o, d, (s, s + 2.0), (l - 0.07, l + 0.07), paint) }
            cam.strip(o, d, (s, s + 2.6), (-0.09, 0.09), rgb(0xe0a63a));
        }
        for l in [-HW + 0.3, HW - 0.3] { cam.strip(o, d, (STOP, S - STOP), (l - 0.06, l + 0.06), paint) }
        if !map.edges[e].low || sim.flood <= 0.0 { continue }
        for i in 0..S as i32 {
            let s = i as f32;
            let deep = sim.water(o + d * (s + 0.5));
            if deep <= 0.0 || !cam.sees(o + d * s, 8.0) { continue }
            cam.strip(o, d, (s, s + 1.0), (-HW, HW), fade(WATER, 0.8 * deep));
            // Gợn sóng lăn tăn trôi ngang rồi biến mất.
            for k in 0..3 {
                let t = sim.time * 0.5 + hash(i, k, e as i32) as f32 % 100.0 / 100.0;
                let l = hash(i, k, t as i32) as f32 % 90.0 / 10.0 - 4.5;
                let c = fade(CREAM, 0.35 * deep * (1.0 - (t.fract() * 2.0 - 1.0).abs()));
                cam.strip(o, d, (s + 0.4, s + 0.5), (l, l + 0.8), c);
            }
        }
    }
    for &(n, c) in &nodes {
        if !cam.sees(c, 14.0) { continue }
        for m in map.neighbors(n) {
            let d = (map.pos(m) - c) / S;
            for i in 0..9 {
                let l = -4.6 + i as f32 * 1.05;
                cam.strip(c, d, (HW + 0.6, HW + 2.7), (l, l + 0.6), paint);
            }
            // Vạch dừng; ở tầm nhìn xa nó kiêm luôn đèn tín hiệu.
            let col = match map.nodes[n].control {
                Control::None => paint,
                _ if fine => WHITE,
                _ if map.may_go(n, d, sim.time) => LIME2,
                _ => RED2,
            };
            let t = if fine { 0.35 } else { 0.9 };
            cam.strip(c, d, (STOP - 0.3, STOP - 0.3 + t), (-HW + 0.4, -0.2), col);
        }
    }
}

/// Mũi tên sơn trên làn bên phải, dọc theo đường cần đi.
fn guide(cam: &Cam, path: &[Vec2], col: Color) {
    for (i, w) in path.windows(2).enumerate() {
        let (len, d) = (w[0].distance(w[1]), (w[1] - w[0]).normalize_or_zero());
        // Chừa lòng ngã tư ở mỗi đầu đoạn, trừ chỗ xe đang đứng và điểm đến.
        let end = len - if i + 2 < path.len() { STOP + 1.0 } else { 3.0 };
        let mut s = if i == 0 { 4.0 } else { STOP + 1.0 };
        while s < end {
            let o = w[0] + d * s + right(d) * 2.5;
            if cam.sees(o, 2.0) {
                let q = |f: f32, l: f32| cam.p(o + d * f + right(d) * l, 0.0);
                cam.poly([q(1.4, 0.0), q(-0.8, 0.6), q(-0.3, 0.0), q(-0.8, -0.6)], fade(col, 0.85));
            }
            s += 4.0;
        }
    }
}

/// Màn mưa phủ lên cảnh, amount 0..1.
pub fn rain(st: &Stage, t: f32, amount: f32) {
    if amount <= 0.0 { return }
    draw_rectangle(0.0, 0.0, st.w, st.h, fade(rgb(0x16243f), 0.3 * amount));
    let area = vec2(st.w + 80.0, st.h + 20.0);
    for i in 0..(220.0 * amount) as i32 {
        let r = |k: i32| hash(i, k, 71) as f32 % 1000.0 / 1000.0;
        let fall = r(1) * area.y + t * (420.0 + 160.0 * r(2));
        let (x, y) = ((r(0) * area.x - fall * 0.25).rem_euclid(area.x) - 20.0, fall % area.y - 10.0);
        draw_line(x, y, x - 3.0, y + 12.0, 1.0, fade(rgb(0xc4d8ea), 0.45));
        // Giọt nước bắn trên mặt đất.
        if i % 3 == 0 {
            let u = t * 3.0 + r(3);
            let q = |k: i32| hash(i, u as i32, k) as f32 % 1000.0 / 1000.0;
            let size = 1.0 + u.fract() * 3.0;
            draw_ellipse_lines((q(4) * st.w).round(), (q(5) * st.h).round(), size, size * 0.5, 0.0, 1.0,
                fade(rgb(0xc4d8ea), 0.5 * (1.0 - u.fract())));
        }
    }
}

fn scenery(cam: &Cam, map: &Map, out: &mut Vec<Obj>) {
    for e in map.open_edges() {
        for (p, prop) in map.props(e) {
            if !cam.sees(p, 10.0) { continue }
            match prop {
                Prop::Tree(h) => out.push(Obj::Tree(p, h)),
                Prop::Post => out.push(Obj::Post(p)),
                _ if cam.k < 8.0 => {}
                Prop::Cart => out.push(Obj::Cart(p)),
                Prop::Parked(b, h) => out.push(Obj::Bike(b, Look { rider: false, cargo: None, ..Look::from_seed(h) })),
                Prop::Person(h) => out.push(Obj::Person(p, Look::from_seed(h).shirt)),
            }
        }
    }
    // Chỗ không có đường là dải cây xanh.
    for e in (0..map.edges.len()).filter(|&e| map.valid(e) && !map.edges[e].open) {
        let (a, b) = map.ends(e);
        let (o, d) = (map.pos(a), (map.pos(b) - map.pos(a)) / S);
        for i in 0..12 {
            let p = o + d * (12.0 + (i / 2) as f32 * 5.2) + right(d) * if i % 2 == 0 { -4.0 } else { 4.0 };
            if cam.sees(p, 10.0) { out.push(Obj::Tree(p, hash(e as i32, i, 13))) }
        }
    }
    let inner = S - 2.0 * (HW + SW);
    let w = inner / 4.0;
    let open = |i: i32, j: i32, horiz: bool| {
        if i < 0 || j < 0 || i >= map.nx as i32 || j >= map.ny as i32 { return false }
        let k = j as usize * map.nx + i as usize;
        map.edges[if horiz { k } else { map.nx * map.ny + k }].open
    };
    for i in -1..map.nx as i32 {
        for j in -1..map.ny as i32 {
            if !(open(i, j, true) || open(i, j + 1, true) || open(i, j, false) || open(i + 1, j, false)) { continue }
            let park = hash(i, j, 99) % 6 == 0;
            for lx in 0..4 {
                for ly in 0..4 {
                    let c = vec2(i as f32, j as f32) * S + (HW + SW) + vec2(lx as f32 + 0.5, ly as f32 + 0.5) * w;
                    if !cam.sees(c, 14.0) { continue }
                    let h = hash(i * 4 + lx, j * 4 + ly, 5);
                    let ring = lx == 0 || ly == 0 || lx == 3 || ly == 3;
                    if park || (!ring && h % 3 == 0) {
                        out.push(Obj::Tree(c, h));
                    } else {
                        out.push(Obj::Lot(c, w, h));
                    }
                }
            }
        }
    }
}

fn lot(cam: &Cam, c: Vec2, w: f32, seed: u32) {
    let r = w / 2.0 - 0.1;
    let (x0, x1, y0, y1) = (c.x - r, c.x + r, c.y - r, c.y + r);
    let floors = 1 + (seed >> 3) % 3;
    let h = floors as f32 * 3.0 + 0.4;
    let tint = rgb([0xe8c97a, 0xd9d2bd, 0x9fc2b4, 0xcf9a78, 0xa9bccb, 0xe3b3a0, 0xc7c98f][(seed >> 6) as usize % 7]);
    let top = cam.p(vec2(x0, y0), h + 2.0);
    let bot = cam.p(vec2(x1, y1), 0.0);
    let (lft, rgt) = (cam.p(vec2(x0, y1), 0.0).x, cam.p(vec2(x1, y0), 0.0).x);
    if bot.y < 0.0 || top.y > cam.h || rgt < 0.0 || lft > cam.w { return }
    let alpha = match cam.focus {
        Some(f) if f.x + f.y < c.x + c.y => {
            let s = cam.p(f, 0.8);
            if s.x > lft - 6.0 && s.x < rgt + 6.0 && s.y > top.y && s.y < bot.y { 0.35 } else { 1.0 }
        }
        _ => 1.0,
    };
    let q = |c: Color, f: f32| fade(shade(c, f), alpha);
    // Hai mặt tường nhìn thấy: mặt y1 (trái, sáng) và mặt x1 (phải, tối).
    for (a, b, out, f) in [
        (vec2(x0, y1), vec2(x1, y1), Vec2::Y, 1.0),
        (vec2(x1, y1), vec2(x1, y0), Vec2::X, 0.72),
    ] {
        cam.wall(a, b, (0.0, h), q(tint, f));
        cam.wall(a, b, (0.0, 0.35), q(rgb(0x6a5f5c), f));
        if cam.k < 8.0 { continue }
        let at = |u: f32| a.lerp(b, u);
        for fl in 1..floors {
            let z = fl as f32 * 3.0;
            cam.wall(a, b, (z + 0.1, z + 0.3), q(tint, f * 0.8));
            for i in 0..3 {
                let u = 0.1 + i as f32 * 0.3;
                let lit = hash(seed as i32, fl as i32, i) % 5 == 0;
                cam.wall(at(u - 0.02), at(u + 0.2), (z + 0.75, z + 2.35), q(CREAM, f * 0.9));
                cam.wall(at(u), at(u + 0.18), (z + 0.9, z + 2.2), q(if lit { rgb(0xf5d77a) } else { rgb(0x4a6478) }, f));
                cam.wall(at(u + 0.08), at(u + 0.1), (z + 0.9, z + 2.2), q(CREAM, f * 0.8));
            }
            if hash(seed as i32, fl as i32, 9) % 3 == 0 {
                cam.wall(at(0.38), at(0.62), (z + 0.45, z + 0.85), q(rgb(0x4f9a4a), f));
            }
        }
        // Tầng trệt: cửa cuốn hoặc mặt tiệm, biển hiệu và mái hiên sọc.
        let sign = rgb([0xc8383a, 0x2d6fb0, 0x2f8f5a, 0xe08a2c, 0x7a4a9a][(seed >> 10) as usize % 5]);
        let open = (seed >> 13) % 3 != 0;
        cam.wall(at(0.08), at(0.92), (0.0, 2.2), q(if open { rgb(0x3a2e36) } else { rgb(0x8c98a0) }, f));
        if open {
            for i in 0..4 {
                let u = 0.12 + i as f32 * 0.2;
                cam.wall(at(u), at(u + 0.14), (0.4, 0.9 + (hash(i, seed as i32, 2) % 7) as f32 * 0.1), q(rgb([0xd9a53a, 0x7db24a, 0xd0603a, 0xe8dcc0][i as usize]), f));
            }
        } else {
            for i in 0..6 { cam.wall(at(0.08), at(0.92), (0.3 + i as f32 * 0.32, 0.36 + i as f32 * 0.32), q(rgb(0x6d7880), f)) }
        }
        cam.wall(at(0.04), at(0.96), (2.3, 2.95), q(sign, f));
        cam.wall(at(0.2), at(0.2 + 0.1 * (3 + seed % 4) as f32), (2.52, 2.72), q(CREAM, f));
        if open {
            for i in 0..8 {
                let (u, v) = (at(0.04 + i as f32 * 0.115), at(0.04 + (i + 1) as f32 * 0.115));
                let c = if i % 2 == 0 { sign } else { CREAM };
                cam.poly([cam.p(u, 2.3), cam.p(v, 2.3), cam.p(v + out * 1.2, 1.9), cam.p(u + out * 1.2, 1.9)], q(c, f * 0.95));
            }
        }
    }
    let ap = |z: f32| [cam.p(vec2(x0, y0), z), cam.p(vec2(x1, y0), z), cam.p(vec2(x1, y1), z), cam.p(vec2(x0, y1), z)];
    if (seed >> 16) % 2 == 0 {
        // Mái ngói bốn chái.
        let e = ap(h);
        let tip = cam.p(c, h + 1.9);
        for (i, f) in [(0, 0.8), (3, 0.9), (1, 0.7), (2, 1.0)] {
            draw_triangle(e[i], e[(i + 1) % 4], tip, q(rgb(0xb5523c), f));
        }
        if cam.k >= 8.0 {
            for i in 1..5 {
                let t = i as f32 / 5.0;
                let (a, b, d) = (e[3].lerp(tip, t), e[2].lerp(tip, t), e[1].lerp(tip, t));
                draw_line(a.x, a.y, b.x, b.y, 1.0, q(rgb(0x8f3d2e), 1.0));
                draw_line(b.x, b.y, d.x, d.y, 1.0, q(rgb(0x8f3d2e), 0.75));
            }
        }
    } else {
        cam.poly(ap(h), q(tint, 0.65));
        cam.flat(vec2(x0 + 0.4, y0 + 0.4), vec2(x1 - 0.4, y1 - 0.4), h, q(rgb(0x9a8f88), 0.95));
        // Bồn nước inox, thứ không mái nhà Sài Gòn nào thiếu.
        let t = cam.p(c - vec2(1.5, 1.0), h);
        let k = cam.k;
        draw_rectangle(t.x - 0.7 * k, t.y - 1.9 * k, 1.4 * k, 1.7 * k, q(rgb(0xc3ccd2), 1.0));
        draw_rectangle(t.x - 0.4 * k, t.y - 1.9 * k, 0.3 * k, 1.7 * k, q(WHITE, 1.0));
        draw_ellipse(t.x, t.y - 1.9 * k, 0.7 * k, 0.35 * k, 0.0, q(rgb(0x9aa5ad), 1.0));
    }
}

fn tree(cam: &Cam, p: Vec2, seed: u32) {
    let k = cam.k;
    let z = 4.2 + (seed >> 4 & 3) as f32 * 0.5;
    let top = cam.p(p, z);
    let alpha = match cam.focus {
        Some(f) if cam.p(f, 0.8).distance(top) < 3.0 * k => 0.35,
        _ => 1.0,
    };
    cam.blob(p, 1.3, fade(BLACK, 0.22));
    let b = cam.p(p, 0.0);
    draw_line(b.x, b.y, top.x, top.y, (0.5 * k).max(1.0), fade(rgb(0x4d382c), alpha));
    draw_line(b.x - 1.0, b.y, top.x - 1.0, top.y, (0.25 * k).max(1.0), fade(rgb(0x7d5f47), alpha));
    let greens = [0x2f5a30, 0x3c7038, 0x4d8a40, 0x6aa84a];
    for (layer, g) in greens.iter().enumerate() {
        for i in 0..5 {
            let h = hash(seed as i32, i, layer as i32 / 2);
            let o = vec2((h % 100) as f32 / 100.0 - 0.5, (h >> 8) as f32 % 100.0 / 100.0 - 0.5) * vec2(3.2, 1.8);
            let o = (o - vec2(0.12, 0.25) * layer as f32) * k;
            let r = (1.15 - layer as f32 * 0.22) * k;
            draw_circle((top.x + o.x).round(), (top.y + o.y).round(), r.max(1.0), fade(rgb(*g), alpha));
        }
    }
}

fn post(cam: &Cam, p: Vec2) {
    let (b, t) = (cam.p(p, 0.0), cam.p(p, 5.5));
    draw_line(b.x, b.y, t.x, t.y, 2.0, rgb(0x6d737c));
    draw_line(t.x, t.y, t.x + 0.9 * cam.k, t.y + 1.0, 2.0, rgb(0x9aa0a8));
    draw_rectangle(t.x + 0.6 * cam.k, t.y, 0.5 * cam.k, 2.0, rgb(0xf5e6a8));
}

fn lamp(cam: &Cam, p: Vec2, c: Color) {
    if cam.k < 8.0 { return }
    let (b, t) = (cam.p(p, 0.0), cam.p(p, 3.6));
    draw_line(b.x, b.y, t.x, t.y, 2.0, rgb(0x565b66));
    draw_rectangle(t.x - 4.0, t.y - 13.0, 8.0, 15.0, INK);
    let green = c == LIME2;
    draw_circle(t.x, t.y - 9.0, 3.0, if green { rgb(0x4a2020) } else { c });
    draw_circle(t.x, t.y - 2.0, 3.0, if green { c } else { rgb(0x1f4024) });
}

fn cart(cam: &Cam, p: Vec2) {
    cam.blob(p, 1.0, fade(BLACK, 0.25));
    let v = |x: f32, y: f32| p + vec2(x, y);
    let steel = rgb(0xb8c2c8);
    cam.wall(v(-0.7, 0.4), v(0.7, 0.4), (0.3, 1.0), steel);
    cam.wall(v(0.7, 0.4), v(0.7, -0.4), (0.3, 1.0), shade(steel, 0.75));
    cam.wall(v(-0.7, 0.4), v(0.7, 0.4), (1.0, 1.6), rgb(0xd9b35a));
    cam.wall(v(0.7, 0.4), v(0.7, -0.4), (1.0, 1.6), rgb(0xa88440));
    cam.flat(v(-0.7, -0.4), v(0.7, 0.4), 1.6, shade(steel, 1.1));
    // Dù che.
    let (b, t) = (cam.p(p, 1.6), cam.p(p, 2.9));
    draw_line(b.x, b.y, t.x, t.y, 1.0, INK);
    draw_ellipse(t.x, t.y, 1.3 * cam.k, 0.55 * cam.k, 0.0, rgb(0xc8383a));
    draw_ellipse(t.x, t.y - 2.0, 0.7 * cam.k, 0.3 * cam.k, 0.0, rgb(0xe8c23a));
}

/// Một mảnh của xe hay người: đoạn thẳng dày (đĩa khi a == b), sắp theo độ sâu rồi mới vẽ.
struct Part {
    depth: f32,
    a: Vec2,
    b: Vec2,
    w: f32,
    c: Color,
}

fn draw_parts(mut parts: Vec<Part>) {
    parts.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    for outline in [true, false] {
        for p in &parts {
            let (w, c) = if outline { (p.w + 2.0, INK) } else { (p.w, p.c) };
            if p.a == p.b {
                draw_circle(p.a.x, p.a.y, w / 2.0, c);
            } else {
                draw_line(p.a.x, p.a.y, p.b.x, p.b.y, w, c);
            }
        }
    }
}

pub fn bike(cam: &Cam, b: &Bike, l: &Look) {
    let k = cam.k;
    let (f, r) = (b.dir(), right(b.dir()));
    if k < 8.0 {
        let (t, h) = (cam.p(b.pos - f * 0.9, 0.4), cam.p(b.pos + f * 0.9, 0.4));
        draw_line(t.x, t.y, h.x, h.y, 4.0, INK);
        draw_line(t.x, t.y, h.x, h.y, 2.0, l.bike);
        let m = cam.p(b.pos, 1.0);
        draw_rectangle(m.x - 2.0, m.y - 2.0, 4.0, 5.0, l.shirt);
        draw_rectangle(m.x - 2.0, m.y - 5.0, 4.0, 3.0, l.helmet);
        return;
    }
    for i in -1..=1 { cam.blob(b.pos + f * i as f32 * 0.5, 0.5, fade(BLACK, 0.2)) }
    let g = |a: f32, s: f32, z: f32| b.pos + f * a + r * (s + z * b.lean.tan());
    let v = |a: f32, s: f32, z: f32| cam.p(g(a, s, z), z);
    let deep = |a: f32, s: f32, z: f32| { let q = g(a, s, z) - b.pos; q.x + q.y + z * 0.35 };
    let mut parts = Vec::with_capacity(48);
    let mut add = |a: (f32, f32, f32), c: (f32, f32, f32), w: f32, col: Color| {
        parts.push(Part {
            depth: (deep(a.0, a.1, a.2) + deep(c.0, c.1, c.2)) / 2.0,
            a: v(a.0, a.1, a.2),
            b: v(c.0, c.1, c.2),
            w: (w * k).max(1.0),
            c: col,
        });
    };
    // Bánh xe: bánh trước xoay theo tay lái trước khi thân xe kịp quay.
    for (at, turn) in [(-0.66f32, 0.0f32), (0.66, b.steer)] {
        let (cs, sn) = (turn.cos(), turn.sin());
        let rim = |t: f32, rad: f32| {
            let u = t.cos() * rad;
            (at + u * cs, u * sn, 0.33 + t.sin() * rad)
        };
        for i in 0..10 {
            let (t0, t1) = (i as f32 * 0.6283, (i + 1) as f32 * 0.6283);
            add(rim(t0, 0.31), rim(t1, 0.31), 0.13, rgb(0x2a2930));
        }
        add((at, 0.0, 0.33), (at, 0.0, 0.33), 0.26, rgb(0xa9adb5));
    }
    let (cs, sn) = (b.steer.cos(), b.steer.sin());
    let grip = |s: f32| (0.36 - s * sn, s * cs, 1.02);
    let dark = shade(l.bike, 0.7);
    add((0.66, 0.0, 0.4), (0.42, 0.0, 0.95), 0.12, rgb(0x8b9098));
    add((-0.78, 0.0, 0.66), (-0.1, 0.0, 0.6), 0.32, l.bike);
    add((-0.6, 0.0, 0.42), (0.1, 0.0, 0.38), 0.24, dark);
    add((0.1, 0.0, 0.4), (0.34, 0.0, 0.42), 0.2, dark);
    add((0.34, 0.0, 0.42), (0.42, 0.0, 0.92), 0.28, l.bike);
    add((-0.6, 0.0, 0.8), (-0.05, 0.0, 0.78), 0.18, rgb(0x33262a));
    add(grip(-0.32), grip(0.32), 0.09, rgb(0x33333c));
    add((0.52, 0.0, 0.92), (0.52, 0.0, 0.92), 0.18, rgb(0xfff2b0));
    add((-0.88, 0.0, 0.68), (-0.88, 0.0, 0.68), 0.16, rgb(0xff4a3a));
    add((-0.9, -0.08, 0.46), (-0.9, 0.08, 0.46), 0.14, WHITE);
    if l.rider {
        let trousers = rgb(0x2b3350);
        for s in [-1.0, 1.0] {
            add((-0.2, 0.14 * s, 0.86), (0.18, 0.2 * s, 0.84), 0.2, trousers);
            add((0.18, 0.2 * s, 0.84), (0.14, 0.2 * s, 0.42), 0.17, trousers);
            add((-0.14, 0.2 * s, 1.36), (0.08, 0.27 * s, 1.1), 0.15, shade(l.shirt, 0.85));
            add((0.08, 0.27 * s, 1.1), grip(0.27 * s), 0.12, rgb(0xe0b08c));
        }
        add((-0.24, 0.0, 0.92), (-0.14, 0.0, 1.36), 0.42, l.shirt);
        add((-0.04, 0.0, 1.66), (-0.04, 0.0, 1.66), 0.4, rgb(0xe0b08c));
        add((-0.1, 0.0, 1.8), (-0.1, 0.0, 1.8), 0.5, l.helmet);
        add((-0.14, 0.0, 1.95), (0.02, 0.0, 1.93), 0.12, shade(l.helmet, 1.25));
    }
    if let Some(c) = l.cargo {
        // Thùng giao hàng: ba lát chồng lên nhau, nắp sáng hơn.
        for (z, c) in [(1.0, shade(c, 0.8)), (1.2, c), (1.4, shade(c, 1.2))] {
            add((-0.86, -0.1, z), (-0.5, 0.1, z), 0.5, c);
        }
        add((-0.95, 0.0, 1.2), (-0.95, 0.0, 1.2), 0.16, CREAM);
    }
    draw_parts(parts);
}

fn person(cam: &Cam, p: Vec2, shirt: Color) {
    figure(cam, p, shirt, rgb(0x2b3350), rgb(0x2a2226), None);
}

/// CSGT, tay cầm gậy chỉ theo hướng d.
fn cop(cam: &Cam, p: Vec2, d: Vec2) {
    figure(cam, p, rgb(0xd9b26a), rgb(0xc49a55), rgb(0xe8cf90), Some(d));
}

fn figure(cam: &Cam, p: Vec2, shirt: Color, legs: Color, head: Color, arm: Option<Vec2>) {
    cam.blob(p, 0.45, fade(BLACK, 0.3));
    let k = cam.k.max(6.0);
    let mut v = vec![];
    let mut add = |a: (f32, f32), b: (f32, f32), w: f32, c: Color| {
        let o = cam.p(p, 0.0);
        let q = |t: (f32, f32)| (o + vec2(t.0 * k, -t.1 * k * 1.1)).round();
        v.push(Part { depth: v.len() as f32, a: q(a), b: q(b), w: (w * k).max(1.0), c });
    };
    add((-0.13, 0.05), (-0.13, 0.75), 0.2, legs);
    add((0.13, 0.05), (0.13, 0.75), 0.2, legs);
    add((0.0, 0.75), (0.0, 1.35), 0.48, shirt);
    if let Some(d) = arm {
        let s = vec2(d.x - d.y, -(d.x + d.y) * 0.5) * 0.6;
        add((0.0, 1.25), (s.x, 1.25 + s.y), 0.16, shirt);
        add((s.x, 1.25 + s.y), (s.x * 1.9, 1.25 + s.y * 1.9), 0.12, WHITE);
        add((-0.2, 0.85), (0.2, 1.3), 0.08, rgb(0x5a3a22));
    }
    add((0.0, 1.62), (0.0, 1.62), 0.42, rgb(0xe0b08c));
    add((-0.14, 1.82), (0.14, 1.82), 0.24, head);
    if arm.is_some() { add((-0.2, 1.74), (0.2, 1.74), 0.08, rgb(0xb8323a)) }
    draw_parts(v);
}
