//! Luật chơi của Shipper Sài Gòn, không phụ thuộc cửa sổ hay bàn phím.
use macroquad::prelude::*;
use pho::sim::*;
use pho::view::{AMBER, LIME2, RED2};

pub const DT: f32 = 1.0 / 60.0;
/// Bán kính nhận/giao hàng.
pub const REACH: f32 = 3.5;
pub const VMAX: f32 = 13.0;
/// Độ bám ngang của lốp (1/giây): càng lớn càng ít trượt.
const GRIP: f32 = 9.0;
const TRAFFIC: usize = 170;
pub const FINE: i32 = 80;
const SHIFT: f32 = 300.0;
/// Mỗi ca có một cơn mưa dài chừng này giây.
const SHOWER: f32 = 110.0;

/// Cấp độ của từng món trong UPGRADES, 0 là đồ zin.
pub type Gear = [i32; 3];
pub const UPGRADES: [(&str, &str); 3] =
    [("Máy", "bốc và nhanh hơn"), ("Lốp", "bám đường, thắng gấp"), ("Thùng", "món đỡ đổ khi va")];

const SHOPS: [(&str, &str); 6] = [
    ("Cơm tấm Cô Ba", "Cơm sườn bì chả"),
    ("Phở Hẻm 42", "Phở tái nạm"),
    ("Bánh mì Chú Tư", "Bánh mì đặc biệt"),
    ("Hủ tiếu Gõ", "Hủ tiếu khô"),
    ("Trà sữa Mây", "Trà sữa full topping"),
    ("Bún bò Dì Sáu", "Bún bò giò heo"),
];
const CUSTOMERS: [&str; 6] = ["Chị Hạnh, lầu 3", "Anh Tú văn phòng", "Bé Na ký túc xá", "Bác Năm đầu hẻm", "Cô Lan tiệm tóc", "Anh Khoa trực đêm"];

#[derive(Default)]
pub struct Input {
    pub gas: bool,
    pub brake: bool,
    pub left: bool,
    pub right: bool,
    pub horn: bool,
}

pub struct Order {
    pub shop: &'static str,
    pub dish: &'static str,
    pub customer: &'static str,
    pub from: Vec2,
    pub to: Vec2,
    pub pay: i32,
    pub limit: f32,
    pub left: f32,
    /// Độ nguyên vẹn của món, 0..1.
    pub food: f32,
}

pub struct Cop {
    pub pos: Vec2,
}

pub struct Game {
    pub sim: Sim,
    gear: [f32; 3],
    pub me: Bike,
    pub order: Order,
    pub carrying: bool,
    pub money: i32,
    pub left: f32,
    pub done: u32,
    pub failed: u32,
    pub fines: u32,
    pub bumps: u32,
    pub cops: Vec<Cop>,
    pub held: f32,
    pub honk: f32,
    pub toast: (String, f32, Color),
    /// Không phạt lại hay tính va quẹt liên tiếp trong lúc còn thời gian này.
    grace: f32,
    /// Vận tốc trượt ngang thân xe, sang phải là dương.
    slip: f32,
    /// Tốc độ góc hiện tại, đuổi theo tay lái.
    yaw: f32,
    /// Độ rung màn hình sau cú va, 0..1.
    pub jolt: f32,
    /// Độ nặng hạt của cơn mưa, 0..1.
    pub rain: f32,
    /// Mưa bắt đầu sau bao nhiêu giây từ đầu ca.
    rain_at: f32,
    bump_cd: f32,
    cop_timer: f32,
    /// Ngã tư đang đi qua và lúc vào có vượt đỏ không.
    inside: Option<usize>,
}

impl Game {
    pub fn new(seed: u64, gear: Gear) -> Self {
        let mut map = Map::grid(6, 5);
        for (n, node) in map.nodes.iter_mut().enumerate() {
            node.control = Control::Timed(n as f32 * 7.0);
        }
        let mut sim = Sim::new(map, seed);
        let roads: Vec<usize> = sim.map.open_edges().collect();
        for _ in 0..10 {
            let e = roads[sim.pick(roads.len())];
            sim.map.edges[e].low = true;
        }
        let me = Bike::new(vec2(2.5 * S, 2.0 * S + 3.0), Vec2::X);
        let mut g = Game {
            order: new_order(&sim, me.pos), sim, me, gear: gear.map(|l| l as f32),
            carrying: false, money: 0, left: SHIFT, done: 0, failed: 0, fines: 0, bumps: 0,
            cops: vec![], held: 0.0, honk: 0.0, toast: (String::new(), 0.0, AMBER),
            grace: 0.0, slip: 0.0, yaw: 0.0, jolt: 0.0, rain: 0.0, rain_at: 0.0, bump_cd: 0.0, cop_timer: 0.0, inside: None,
        };
        g.rain_at = g.sim.rand(30.0, 120.0);
        g.sim.bodies = vec![g.me];
        for _ in 0..TRAFFIC * 3 { g.fill(8.0) }
        g
    }

    pub fn over(&self) -> bool {
        self.left <= 0.0
    }

    pub fn target(&self) -> Vec2 {
        if self.carrying { self.order.to } else { self.order.from }
    }

    fn say(&mut self, s: impl Into<String>, c: Color) {
        self.toast = (s.into(), 2.5, c);
    }

    /// Thả thêm một xe quanh người chơi, cách ít nhất `min` mét.
    fn fill(&mut self, min: f32) {
        if self.sim.agents.len() >= TRAFFIC { return }
        let es: Vec<usize> = self.sim.map.open_edges().collect();
        let e = es[self.sim.pick(es.len())];
        let (mut a, mut b) = self.sim.map.ends(e);
        if self.sim.pick(2) == 0 { (a, b) = (b, a) }
        let s = self.sim.rand(HW + 2.0, S - STOP - 2.0);
        let p = self.sim.map.pos(a).lerp(self.sim.map.pos(b), s / S);
        let d = p.distance(self.me.pos);
        if d > min && d < 85.0 { self.sim.spawn(a, b, s, None); }
    }

    pub fn step(&mut self, i: &Input) {
        self.left -= DT;
        for t in [&mut self.held, &mut self.honk, &mut self.grace, &mut self.bump_cd, &mut self.jolt, &mut self.toast.1] {
            *t = (*t - DT).max(0.0);
        }
        self.weather();
        self.patrol();
        self.drive(i);
        self.sim.bodies.clear();
        self.sim.bodies.push(self.me);
        if self.honk > 0.0 {
            // Tiếng còi là một "bóng" chạy trước đầu xe, dòng xe thấy sắp va nên dạt ra.
            let mut ghost = self.me;
            ghost.pos += ghost.dir() * 3.0;
            ghost.speed += 5.0;
            if self.sim.agents.iter().all(|a| a.bike.overlap(&ghost).is_none()) { self.sim.bodies.push(ghost) }
        }
        self.sim.step(DT);
        self.collide();
        let me = self.me.pos;
        self.sim.agents.retain(|a| a.bike.pos.distance_squared(me) < 90.0 * 90.0);
        for _ in 0..3 { self.fill(48.0) }
        self.police();
        self.deliver();
    }

    /// Mưa tạnh rồi nước còn rút chậm, nên đường ngập lâu hơn mưa.
    fn weather(&mut self) {
        let t = SHIFT - self.left;
        let raining = (self.rain_at..self.rain_at + SHOWER).contains(&t);
        if raining && self.rain == 0.0 { self.say("Mưa rồi! Đường trơn, coi chừng đoạn ngập", AMBER) }
        self.rain = (self.rain + if raining { DT } else { -DT } / 8.0).clamp(0.0, 1.0);
        let rise = (self.rain - self.sim.flood).clamp(-DT / 60.0, DT / 25.0);
        self.sim.flood += rise;
    }

    /// Vận tốc thật của xe, gồm cả phần trượt ngang.
    fn vel(&self) -> Vec2 {
        self.me.vel() + right(self.me.dir()) * self.slip
    }

    fn set_vel(&mut self, v: Vec2) {
        let d = self.me.dir();
        (self.me.speed, self.slip) = (v.dot(d), v.dot(right(d)));
    }

    fn drive(&mut self, i: &Input) {
        if self.held > 0.0 {
            (self.me.speed, self.slip, self.yaw) = (0.0, 0.0, 0.0);
            return;
        }
        if i.horn && self.honk <= 0.0 { self.honk = 0.6 }
        let [engine, tires, _] = self.gear;
        let (rain, water) = (self.rain, self.sim.water(self.me.pos));
        let b = &mut self.me;
        let walk = self.sim.map.zone(b.pos) == Zone::Walk;
        let top = (VMAX + engine) * if walk { 0.6 } else { 1.0 - 0.55 * water };
        let acc = if i.brake {
            if b.speed > 0.0 { -14.0 * (1.0 + tires * 0.1) * (1.0 - 0.35 * rain) } else { -3.0 }
        } else if i.gas && b.speed < top {
            // Bốc ở ga đầu, đuối dần khi gần tốc độ tối đa.
            (8.0 + engine) * (1.0 - b.speed / top) + 0.8
        } else {
            -b.speed.signum() * if b.speed.abs() > top { 8.0 } else { 2.5 }
        };
        let was = b.speed;
        b.speed = (b.speed + acc * DT).max(-2.0);
        if !i.gas && !i.brake && was * b.speed < 0.0 { b.speed = 0.0 }
        // Bán kính cua nở theo tốc độ: chạy nhanh thì khó bẻ gắt.
        let grip = (b.speed / 3.0).clamp(-1.0, 1.0) * 2.9 / (1.0 + (b.speed.abs() / 11.0).powi(2));
        let w = (i.right as i32 - i.left as i32) as f32 * grip;
        self.yaw += (w - self.yaw) * (12.0 * DT);
        // Quay đầu xe trước, đà cũ còn giữ hướng cũ rồi lốp mới kéo dần về.
        let mut v = self.vel();
        self.me.turn(self.yaw, DT);
        self.set_vel(v);
        self.slip *= 1.0 - GRIP * (1.0 + tires * 0.2) * (1.0 - 0.6 * rain) * DT;
        v = self.vel();
        // Chạm tường: mất phần vận tốc đâm vào tường, trượt theo cạnh còn đi được.
        let p = self.me.pos;
        for u in [v, vec2(v.x, 0.0), vec2(0.0, v.y), Vec2::ZERO] {
            if self.sim.map.zone(p + u * DT) != Zone::Block {
                self.me.pos += u * DT;
                if u != v { self.set_vel(u) }
                return;
            }
        }
    }

    fn collide(&mut self) {
        let (mut hit, mut what) = (0f32, "Va quẹt");
        let vel = self.vel();
        for a in &mut self.sim.agents {
            if let Some((pen, dir)) = self.me.overlap(&a.bike) {
                let rel = (vel - a.bike.vel()).length();
                let p = self.me.pos + dir * pen;
                if self.sim.map.zone(p) != Zone::Block { self.me.pos = p }
                // Đứng yên hay bị húc từ sau thì không phải lỗi của mình, món không đổ.
                if vel.length() > 1.0 && vel.dot(dir) < 0.5 { hit = hit.max(rel) }
                a.bike.speed *= 0.5;
            }
        }
        if hit > 3.0 && self.bump_cd <= 0.0 { self.me.speed *= 0.3 } else if hit > 0.0 { self.me.speed *= 0.97 }
        let edge = self.sim.map.edge_at(self.me.pos);
        for (p, prop) in edge.map_or(vec![], |(e, _)| self.sim.map.props(e)) {
            let (touch, name) = match prop {
                Prop::Tree(_) => (self.me.overlap_disc(p, 0.25), "Tông gốc cây"),
                Prop::Cart => (self.me.overlap_disc(p, 0.65), "Tông xe hàng rong"),
                Prop::Parked(b, _) => (self.me.overlap(&b), "Tông xe đậu"),
                Prop::Post | Prop::Person(_) => continue,
            };
            let Some((pen, dir)) = touch else { continue };
            let q = self.me.pos + dir * pen;
            if self.sim.map.zone(q) != Zone::Block { self.me.pos = q }
            // Vật đứng yên: dội lại phần đâm thẳng, giữ phần sượt qua.
            let v = self.vel();
            let into = -v.dot(dir);
            if into <= 0.0 { continue }
            self.set_vel(v + dir * into * 1.25);
            if into > hit { (hit, what) = (into, name) }
        }
        if hit > 3.0 && self.bump_cd <= 0.0 {
            self.bump_cd = 1.0;
            self.bumps += 1;
            self.jolt = (hit / 12.0).min(1.0);
            if self.carrying {
                self.order.food = (self.order.food - hit * 0.02 * (1.0 - self.gear[2] * 0.2)).max(0.0);
                self.say(format!("{what}! Món ăn bị đổ một ít"), RED2);
            } else {
                self.say(format!("{what}! Chạy cẩn thận"), RED2);
            }
        }
    }

    /// Đổi chốt CSGT mỗi 45 giây.
    fn patrol(&mut self) {
        self.cop_timer -= DT;
        if self.cop_timer > 0.0 { return }
        self.cop_timer = 45.0;
        self.sim.map.nodes.iter_mut().for_each(|n| n.police = false);
        self.cops.clear();
        while self.cops.len() < 5 {
            let node = self.sim.pick(self.sim.map.nodes.len());
            let pos = self.sim.map.pos(node) + (HW + 1.6);
            // Không cho CSGT hiện ra ngay trước mặt người chơi.
            if self.sim.map.nodes[node].police || pos.distance(self.me.pos) < 35.0 { continue }
            self.sim.map.nodes[node].police = true;
            self.cops.push(Cop { pos });
        }
    }

    /// Lỗi người chơi đang phạm ngay lúc này.
    pub fn offence(&mut self) -> Option<&'static str> {
        let map = &self.sim.map;
        let p = self.me.pos;
        let n = map.nearest_node(p);
        let inside = (p - map.pos(n)).abs().max_element() < HW;
        let d = self.me.dir();
        let entered = inside && self.inside != Some(n);
        self.inside = inside.then_some(n);
        if entered {
            // Hướng vào suy từ phía mà xe vừa đi tới.
            let r = map.pos(n) - p;
            let from = if r.x.abs() > r.y.abs() { vec2(r.x.signum(), 0.0) } else { vec2(0.0, r.y.signum()) };
            if from.dot(d) > 0.3 && !map.may_go(n, from, self.sim.time) { return Some("vượt đèn đỏ") }
        }
        if self.me.speed < 2.0 { return None }
        if map.zone(p) == Zone::Walk { return Some("chạy trên vỉa hè") }
        let (e, axis) = map.edge_at(p)?;
        let (a, _) = map.ends(e);
        let along = d.dot(axis);
        let lat = (p - map.pos(a)).dot(right(axis)) * along.signum();
        (along.abs() > 0.7 && lat < -0.8).then_some("đi ngược chiều")
    }

    fn police(&mut self) {
        let Some(why) = self.offence() else { return };
        let seen = self.cops.iter().any(|c| c.pos.distance(self.me.pos) < 20.0);
        if !seen || self.grace > 0.0 { return }
        self.money -= FINE;
        self.fines += 1;
        self.held = 3.0;
        self.grace = 9.0;
        self.say(format!("TOÉT! Phạt {FINE}.000đ: {why}"), RED2);
    }

    fn deliver(&mut self) {
        self.order.left -= DT;
        if self.order.left <= 0.0 {
            self.failed += 1;
            self.say("Khách hủy đơn vì chờ quá lâu", RED2);
            self.next_order();
            return;
        }
        if self.me.pos.distance(self.target()) > REACH || self.me.speed.abs() > 4.0 { return }
        if !self.carrying {
            self.carrying = true;
            self.say("Đã nhận món, giao thôi!", AMBER);
            return;
        }
        let tip = (self.order.left / self.order.limit * 30.0) as i32;
        let got = ((self.order.pay + tip) as f32 * self.order.food) as i32;
        self.money += got;
        self.done += 1;
        self.say(format!("Giao xong! +{got}.000đ (gồm {tip}.000đ tiền tip)"), LIME2);
        self.next_order();
    }

    fn next_order(&mut self) {
        self.carrying = false;
        self.order = new_order(&self.sim, self.me.pos);
    }

    /// Bot chạy đúng luật, dùng để test và chụp ảnh.
    pub fn bot(&self) -> Input {
        let map = &self.sim.map;
        let (p, t, d) = (self.me.pos, self.target(), self.me.dir());
        let n = map.nearest_node(p);
        // Đi theo đường: nút kế tiếp trên đường ngắn nhất, rồi mới tới điểm đích.
        let (te, _) = map.edge_at(t).unwrap();
        let (ta, tb) = map.ends(te);
        let here = map.edge_at(p).map(|x| x.0);
        let lane = |a: usize, b: usize, s: f32| {
            let ax = (map.pos(b) - map.pos(a)) / S;
            map.pos(a) + ax * s + right(ax) * 2.6
        };
        let mut hold = false;
        let aim = if here == Some(te) {
            let ax = map.pos(tb) - map.pos(ta);
            let (a, b) = if (t - p).dot(ax) > 0.0 { (ta, tb) } else { (tb, ta) };
            let s = (p - map.pos(a)).dot((map.pos(b) - map.pos(a)) / S);
            if p.distance(t) < 8.0 { t } else { lane(a, b, s + 5.0) }
        } else {
            // Trên lưới, quãng đường từ một nút tới đích đúng bằng khoảng cách L1.
            // Cộng thêm cho phía sau lưng để bot không đổi ý quay đầu liên tục.
            let l1 = |a: Vec2, b: Vec2| (a - b).abs().element_sum();
            let cost = |m: usize| {
                let r = map.pos(m) - p;
                l1(map.pos(m), t) + l1(map.pos(m), p) - 12.0 * r.normalize_or_zero().dot(d)
            };
            match here {
                Some(e) => {
                    let (a, b) = map.ends(e);
                    let (a, b) = if cost(a) < cost(b) { (b, a) } else { (a, b) };
                    let ax = (map.pos(b) - map.pos(a)) / S;
                    let s = (p - map.pos(a)).dot(ax);
                    let line = S - STOP - s;
                    hold = line > -0.5 && line < 5.0 && !map.may_go(b, ax, self.sim.time);
                    lane(a, b, s + 5.0)
                }
                None => {
                    let goal = if n == ta { tb } else if n == tb { ta } else {
                        map.neighbors(n).into_iter().min_by(|&a, &b| cost(a).total_cmp(&cost(b))).unwrap()
                    };
                    lane(n, goal, HW + 4.0)
                }
            }
        };
        let turn = wrap((aim - p).y.atan2((aim - p).x) - self.me.heading);
        let blocked = self.sim.agents.iter().any(|a| {
            let r = a.bike.pos - p;
            r.dot(d) > 0.0 && r.dot(d) < 1.8 + self.me.speed * 0.5 && r.dot(right(d)).abs() < 0.9
        });
        let cap = if p.distance(t) < 7.0 { 3.0 } else if turn.abs() > 0.5 || here.is_none() { 4.5 } else { 9.0 };
        let slow = hold || blocked || self.me.speed > cap;
        Input {
            gas: !slow,
            brake: slow && self.me.speed > 0.3,
            left: turn < -0.08,
            right: turn > 0.08,
            horn: blocked,
        }
    }
}

/// Điểm sát lề phải của một đoạn đường bất kỳ, cách `from` từ lo tới hi mét.
fn curbside(sim: &Sim, from: Vec2, lo: f32, hi: f32) -> Vec2 {
    let es: Vec<usize> = sim.map.open_edges().collect();
    loop {
        let (a, b) = sim.map.ends(es[sim.pick(es.len())]);
        let ax = (sim.map.pos(b) - sim.map.pos(a)) / S;
        let side = if sim.pick(2) == 0 { 1.0 } else { -1.0 };
        let p = sim.map.pos(a) + ax * sim.rand(16.0, 34.0) + right(ax) * side * (HW - 1.0);
        if (lo..hi).contains(&p.distance(from)) { return p }
    }
}

fn new_order(sim: &Sim, me: Vec2) -> Order {
    let (shop, dish) = SHOPS[sim.pick(SHOPS.len())];
    let from = curbside(sim, me, 25.0, 110.0);
    let to = curbside(sim, from, 60.0, 190.0);
    // Quãng đường theo ô bàn cờ, không phải đường chim bay.
    let km = |a: Vec2, b: Vec2| (a - b).abs().element_sum();
    let limit = 30.0 + (km(me, from) + km(from, to)) / 4.5;
    Order {
        shop, dish, customer: CUSTOMERS[sim.pick(CUSTOMERS.len())],
        from, to, pay: 20 + (km(from, to) / 5.0) as i32, limit, left: limit, food: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_law_abiding_rider_can_finish_orders_in_a_full_shift() {
        // Từng ca dao động mạnh theo seed nên xét tổng nhiều ca.
        let shifts: Vec<_> = (1..=4).map(|seed| std::thread::spawn(move || {
            let mut g = Game::new(seed, [0; 3]);
            while !g.over() {
                let i = g.bot();
                g.step(&i);
            }
            println!("đơn {} trễ {} tiền {} phạt {} va {}", g.done, g.failed, g.money, g.fines, g.bumps);
            (g.done, g.money)
        })).collect();
        let (done, money) = shifts.into_iter().map(|h| h.join().unwrap()).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        assert!(done >= 12, "4 ca chỉ giao được {done} đơn");
        assert!(money > 0);
    }

    #[test]
    fn offences_cost_money_only_when_an_officer_is_near() {
        for (near, fine) in [(true, FINE), (false, 0)] {
            let mut g = Game::new(5, [0; 3]);
            g.sim.agents.clear();
            let n = 8;
            let away = if near { 12.0 } else { 25.0 };
            g.cops = vec![Cop { pos: g.sim.map.pos(n) }];
            g.me = Bike::new(g.sim.map.pos(n) + vec2(away, HW + 1.5), Vec2::X);
            g.me.speed = 5.0;
            assert_eq!(g.offence(), Some("chạy trên vỉa hè"));
            g.police();
            g.police();
            assert_eq!(g.money, -fine);
        }
    }

    #[test]
    fn wrong_way_and_red_light_are_detected() {
        let mut g = Game::new(5, [0; 3]);
        let c = g.sim.map.pos(8);
        g.me = Bike::new(c + vec2(-20.0, 3.0), Vec2::X);
        g.me.speed = 5.0;
        assert_eq!(g.offence(), None);
        g.me.pos.y = c.y - 3.0;
        assert_eq!(g.offence(), Some("đi ngược chiều"));
        for (go, want) in [(Go::X, None), (Go::Y, Some("vượt đèn đỏ"))] {
            g.sim.map.nodes[8].control = Control::Hand(go);
            g.inside = None;
            g.me.pos = c + vec2(-HW + 0.2, 3.0);
            assert_eq!(g.offence(), want);
        }
    }

    #[test]
    fn solid_things_on_the_sidewalk_stop_the_bike_and_spoil_food() {
        let solid: [fn(&Prop) -> bool; 3] =
            [|p| matches!(p, Prop::Tree(_)), |p| matches!(p, Prop::Cart), |p| matches!(p, Prop::Parked(..))];
        for is in solid {
            let mut g = Game::new(5, [0; 3]);
            g.carrying = true;
            let map = &g.sim.map;
            let (e, p) = map.open_edges()
                .flat_map(|e| map.props(e).into_iter().map(move |x| (e, x)))
                .find_map(|(e, (p, x))| is(&x).then_some((e, p)))
                .unwrap();
            // Lao từ lòng đường thẳng vào vật.
            let (a, b) = map.ends(e);
            let axis = (map.pos(b) - map.pos(a)) / S;
            let out = right(axis) * (p - map.pos(a)).dot(right(axis)).signum();
            g.me = Bike::new(p - out * 4.0, out);
            g.me.speed = 9.0;
            for _ in 0..60 {
                g.sim.agents.clear();
                g.drive(&Input { gas: true, ..Default::default() });
                g.collide();
                assert!((g.me.pos - p).dot(out) < 0.0, "đi xuyên qua vật");
            }
            assert_eq!(g.bumps, 1);
            assert!(g.order.food < 0.95);
        }
    }

    #[test]
    fn being_hit_while_stopped_or_from_behind_is_not_the_riders_fault() {
        // (tốc độ mình, tốc độ xe kia, xe kia ở phía trước?, có tính va quẹt không)
        for (mine, other, ahead, bump) in [(0.0, 8.0, false, 0), (4.0, 9.0, false, 0), (8.0, 0.0, true, 1)] {
            let mut g = Game::new(5, [0; 3]);
            g.carrying = true;
            g.sim.agents.truncate(1);
            g.me = Bike::new(g.sim.map.pos(8) + vec2(20.0, 3.0), Vec2::X);
            g.me.speed = mine;
            let npc = &mut g.sim.agents[0].bike;
            *npc = Bike::new(g.me.pos + Vec2::X * if ahead { 1.4 } else { -1.4 }, Vec2::X);
            npc.speed = other;
            g.collide();
            assert_eq!(g.bumps, bump, "mình {mine}, xe kia {other}");
            assert_eq!(g.order.food < 1.0, bump > 0);
        }
    }

    #[test]
    fn upgrades_make_the_bike_faster_and_the_box_safer() {
        let ride = |gear: Gear| {
            let mut g = Game::new(5, gear);
            g.sim.agents.clear();
            let mut far = 0.0;
            for _ in 0..240 {
                g.drive(&Input { gas: true, ..Default::default() });
                far += g.me.speed * DT;
            }
            let from = far;
            while g.me.speed > 0.0 {
                g.drive(&Input { brake: true, ..Default::default() });
                far += g.me.speed * DT;
            }
            (from, far - from)
        };
        let zin = ride([0; 3]);
        assert!(ride([3, 0, 0]).0 > zin.0 * 1.1);
        assert!(ride([0, 3, 0]).1 < zin.1 * 0.85);
        let food = |gear: Gear| {
            let mut g = Game::new(5, gear);
            g.carrying = true;
            g.sim.agents.truncate(1);
            let npc = g.sim.agents[0].bike;
            g.me = Bike::new(npc.pos - npc.dir() * 1.2, npc.dir());
            g.me.speed = 25.0;
            g.collide();
            g.order.food
        };
        assert!(food([0; 3]) < food([0, 0, 3]) && food([0, 0, 3]) < 1.0);
    }

    #[test]
    fn rain_makes_roads_slippery_and_floods_only_the_low_ones() {
        let mut g = Game::new(5, [0; 3]);
        g.sim.agents.clear();
        let mid = |g: &Game, low: bool| {
            let map = &g.sim.map;
            let e = map.open_edges().find(|&e| map.edges[e].low == low).unwrap();
            let (a, b) = map.ends(e);
            (map.pos(a).lerp(map.pos(b), 0.5), map.pos(b) - map.pos(a))
        };
        // Chạy hết ga giữa đoạn đường rồi bẻ lái: (tốc độ đạt được, độ trượt ngang).
        let ride = |g: &mut Game, low: bool| {
            let (p, d) = mid(g, low);
            g.me = Bike::new(p, d / S);
            (g.slip, g.yaw) = (0.0, 0.0);
            for _ in 0..180 {
                g.me.pos = p;
                g.drive(&Input { gas: true, ..Default::default() });
            }
            let v = g.me.speed;
            for _ in 0..20 { g.drive(&Input { gas: true, right: true, ..Default::default() }) }
            (v, g.slip.abs())
        };
        let dry = ride(&mut g, false);
        assert_eq!(ride(&mut g, true).0, dry.0);
        let run = |g: &mut Game, secs: f32| for _ in 0..(secs / DT) as usize {
            g.left -= DT;
            g.weather();
        };
        let wait = g.rain_at + 60.0;
        run(&mut g, wait);
        assert_eq!((g.rain, g.sim.water(mid(&g, false).0)), (1.0, 0.0));
        assert!(g.sim.water(mid(&g, true).0) > 0.9);
        assert!(ride(&mut g, false).1 > dry.1 * 1.4, "mưa phải trơn hơn");
        assert!(ride(&mut g, true).0 < dry.0 * 0.6, "ngập phải chậm lại");
        run(&mut g, SHOWER + 30.0);
        assert_eq!((g.rain, g.sim.flood), (0.0, 0.0));
    }
}
