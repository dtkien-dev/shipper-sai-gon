//! Luật chơi của Shipper Sài Gòn, không phụ thuộc cửa sổ hay bàn phím.
use crate::goals::*;
use crate::lang::{english, t, vnd, Text};
use macroquad::prelude::*;
use pho::sim::*;
use pho::view::{AMBER, LIME2, RED2};

pub const DT: f32 = 1.0 / 60.0;
/// Bán kính nhận/giao hàng.
pub const REACH: f32 = 3.5;
pub const VMAX: f32 = 13.0;
/// Độ bám ngang của lốp (1/giây): càng lớn càng ít trượt.
const GRIP: f32 = 13.0;
pub const FINE: i32 = 80;
const SHIFT: f32 = 300.0;
const START: Vec2 = vec2(2.5 * S, 2.0 * S + 3.0);
/// Mỗi ca có một cơn mưa dài chừng này giây.
const SHOWER: f32 = 110.0;
/// Số xe trên đường trong ca tập lái.
const LESSON_TRAFFIC: usize = 15;

/// Cấp độ của từng món trong UPGRADES, 0 là đồ zin.
pub type Gear = [i32; 3];
pub const UPGRADES: [(Text, Text); 3] = [
    (("Máy", "Engine"), ("bốc và nhanh hơn", "quicker and faster")),
    (("Lốp", "Tires"), ("bám đường, thắng gấp", "more grip, shorter braking")),
    (("Thùng", "Box"), ("món đỡ đổ khi va", "food spills less")),
];

pub struct Level {
    pub name: Text,
    pub note: Text,
    /// Nhân với hạn giờ của mỗi đơn.
    time: f32,
    /// Nhân với tiền công.
    pay: f32,
    /// Số xe quanh người chơi: đầu ca, lúc đông nhất.
    traffic: (usize, usize),
    /// Số chốt CSGT: đầu ca, lúc nhiều nhất.
    cops: (usize, usize),
    /// Số đơn nhận cùng lúc nhiều nhất.
    orders: usize,
}
pub const LEVELS: [Level; 3] = [
    Level { name: ("DỄ", "EASY"), note: ("đường vắng, khách kiên nhẫn, công thấp", "quiet roads, patient customers, low pay"), time: 1.4, pay: 0.8, traffic: (50, 100), cops: (1, 3), orders: 2 },
    Level { name: ("TRUNG BÌNH", "MEDIUM"), note: ("đông dần, tối đa ba đơn cùng lúc", "traffic builds up, three orders at once"), time: 1.0, pay: 1.0, traffic: (90, 170), cops: (3, 6), orders: 3 },
    Level { name: ("KHÓ", "HARD"), note: ("kẹt xe, nhiều CSGT, hẹn gắt, công cao", "jams, many cops, tight limits, high pay"), time: 0.8, pay: 1.5, traffic: (130, 200), cops: (5, 8), orders: 3 },
];

const SHOPS: [(&str, Text); 12] = [
    ("Cơm tấm Cô Ba", ("Cơm sườn bì chả", "Grilled pork rice")),
    ("Phở Hẻm 42", ("Phở tái nạm", "Beef pho")),
    ("Bánh mì Chú Tư", ("Bánh mì đặc biệt", "Special banh mi")),
    ("Hủ tiếu Gõ", ("Hủ tiếu khô", "Dry rice noodles")),
    ("Trà sữa Mây", ("Trà sữa trân châu", "Loaded milk tea")),
    ("Bún bò Dì Sáu", ("Bún bò giò heo", "Spicy beef noodles")),
    ("Bún đậu Ngõ Nhỏ", ("Bún đậu mắm tôm", "Tofu noodles")),
    ("Bánh xèo Bà Tám", ("Bánh xèo tôm thịt", "Crispy pancake")),
    ("Cháo lòng Út Mập", ("Cháo lòng đủ thứ", "Pork offal congee")),
    ("Gỏi cuốn Cô Ty", ("Gỏi cuốn tôm thịt", "Fresh spring rolls")),
    ("Cà phê Vợt", ("Bạc xỉu đá", "Iced milk coffee")),
    ("Chè Kỳ Lạ", ("Chè thập cẩm", "Mixed sweet soup")),
];
const CUSTOMERS: [Text; 12] = [
    ("Chị Hạnh, lầu 3", "Ms. Hạnh, 3rd fl."),
    ("Anh Tú văn phòng", "Office guy Tú"),
    ("Bé Na ký túc xá", "Na from the dorm"),
    ("Bác Năm đầu hẻm", "Uncle Năm"),
    ("Cô Lan tiệm tóc", "Hairdresser Lan"),
    ("Anh Khoa trực đêm", "Night-shift Khoa"),
    ("Chú Bảy sửa xe", "Mechanic Bảy"),
    ("Cô giáo Mai", "Teacher Mai"),
    ("Nhóm bạn đá banh", "Football crew"),
    ("Dì Tư bán vé số", "Lottery lady Tư"),
    ("Anh Long phòng gym", "Gym guy Long"),
    ("Bà Sáu chung cư", "Granny Sáu"),
];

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
    pub dish: Text,
    pub customer: Text,
    pub from: Vec2,
    pub to: Vec2,
    pub pay: i32,
    pub limit: f32,
    pub left: f32,
    /// Độ nguyên vẹn của món, 0..1.
    pub food: f32,
    /// Đã lấy món, đang trên đường giao.
    pub carrying: bool,
}

impl Order {
    pub fn target(&self) -> Vec2 {
        if self.carrying { self.to } else { self.from }
    }
    pub fn name(&self) -> &'static str {
        if self.carrying { t(self.customer) } else { self.shop }
    }
}

pub struct Cop {
    pub pos: Vec2,
}

pub struct Game {
    pub sim: Sim,
    /// Vị trí trong LEVELS.
    pub level: usize,
    gear: [f32; 3],
    pub me: Bike,
    pub orders: Vec<Order>,
    pub money: i32,
    pub left: f32,
    pub done: u32,
    pub failed: u32,
    pub fines: u32,
    pub bumps: u32,
    /// Số đếm cho nhiệm vụ, xem các hằng vị trí trong goals.
    pub runs: [u32; MISSIONS.len()],
    /// Nhiệm vụ của ca, là vị trí trong MISSIONS.
    pub mission: usize,
    pub mission_done: bool,
    /// Bước đang tập, None là ca thật.
    pub lesson: Option<usize>,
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
    pub fn new(seed: u64, gear: Gear, level: usize) -> Self {
        let mut map = Map::grid(6, 5);
        for (n, node) in map.nodes.iter_mut().enumerate() {
            node.control = Control::Timed(n as f32 * 7.0);
        }
        let mut sim = Sim::new(map, seed);
        close_streets(&mut sim);
        let roads: Vec<usize> = sim.map.open_edges().collect();
        for _ in 0..10 {
            let e = roads[sim.pick(roads.len())];
            sim.map.edges[e].low = true;
        }
        let me = Bike::new(START, Vec2::X);
        let mut g = Game {
            orders: vec![new_order(&sim, me.pos, &[], 0, &LEVELS[level])], sim, level, me, gear: gear.map(|l| l as f32),
            money: 0, left: SHIFT, done: 0, failed: 0, fines: 0, bumps: 0,
            runs: [0; MISSIONS.len()], mission: 0, mission_done: false, lesson: None,
            cops: vec![], held: 0.0, honk: 0.0, toast: (String::new(), 0.0, AMBER),
            grace: 0.0, slip: 0.0, yaw: 0.0, jolt: 0.0, rain: 0.0, rain_at: 0.0, bump_cd: 0.0, cop_timer: 0.0, inside: None,
        };
        g.rain_at = g.sim.rand(30.0, 120.0);
        g.sim.bodies = vec![g.me];
        for _ in 0..LEVELS[level].traffic.1 * 3 { g.fill(8.0) }
        g.mission = g.sim.pick(MISSIONS.len());
        g.say(format!("{}: {}, {} {}", t(("Nhiệm vụ", "Mission")), t(MISSIONS[g.mission].0), t(("thưởng", "bonus")), vnd(g.bonus())), AMBER);
        g.toast.1 = 6.0;
        g
    }

    /// Ca tập lái: đường vắng, không CSGT, không mưa, không tính giờ; giao xong một đơn là hết.
    pub fn lesson(seed: u64, gear: Gear) -> Self {
        let mut g = Self::new(seed, gear, 0);
        g.lesson = Some(0);
        g.sim.agents.truncate(LESSON_TRAFFIC);
        g.toast.1 = 0.0;
        g
    }

    /// Tiền thưởng nhiệm vụ của ca này.
    pub fn bonus(&self) -> i32 {
        (MISSIONS[self.mission].2 as f32 * LEVELS[self.level].pay) as i32
    }

    /// Làm được bước đang tập thì sang bước kế.
    fn teach(&mut self, i: &Input) {
        let Some(k) = self.lesson else { return };
        let ok = match k {
            0 => self.me.speed > 4.0,
            1 => (wrap(self.me.heading * 4.0) / 4.0).abs() > 0.3,
            2 => i.brake && self.me.speed < 3.0,
            3 => self.done > 0 || self.orders[0].carrying,
            _ => self.done > 0,
        };
        if !ok { return }
        if k + 1 < LESSON.len() { self.lesson = Some(k + 1) } else { self.left = 0.0 }
    }

    pub fn over(&self) -> bool {
        self.left <= 0.0
    }

    /// Đơn gấp nhất, là đơn được dẫn đường.
    pub fn focus(&self) -> &Order {
        self.orders.iter().min_by(|a, b| a.left.total_cmp(&b.left)).expect("luôn có ít nhất một đơn")
    }

    /// Đường nên đi tới chỗ lấy hoặc giao của đơn gấp nhất.
    pub fn path(&self) -> Vec<Vec2> {
        self.sim.map.path(self.me.pos, self.me.dir(), self.focus().target())
    }

    fn say(&mut self, s: impl Into<String>, c: Color) {
        self.toast = (s.into(), 2.5, c);
    }

    /// Thả thêm một xe quanh người chơi, cách ít nhất `min` mét.
    fn fill(&mut self, min: f32) {
        let (from, most) = LEVELS[self.level].traffic;
        // Đầu ca đường thoáng, giao càng nhiều đơn càng đông.
        let cap = if self.lesson.is_some() { LESSON_TRAFFIC } else { (from + self.done as usize * 16).min(most) };
        if self.sim.agents.len() >= cap { return }
        let es: Vec<usize> = self.sim.map.open_edges().collect();
        let e = es[self.sim.pick(es.len())];
        let (mut a, mut b) = self.sim.map.ends(e);
        if self.sim.pick(2) == 0 { (a, b) = (b, a) }
        let s = self.sim.rand(HW + 2.0, S - STOP - 2.0);
        let p = self.sim.map.pos(a).lerp(self.sim.map.pos(b), s / S);
        let d = p.distance(self.me.pos);
        if d > min && d < 85.0 { self.sim.spawn(a, b, s); }
    }

    pub fn step(&mut self, i: &Input) {
        if self.lesson.is_none() { self.left -= DT }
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
        self.teach(i);
    }

    /// Mưa tạnh rồi nước còn rút chậm, nên đường ngập lâu hơn mưa.
    fn weather(&mut self) {
        let now = SHIFT - self.left;
        let raining = (self.rain_at..self.rain_at + SHOWER).contains(&now);
        if raining && self.rain == 0.0 { self.say(t(("Mưa rồi! Đường trơn, coi chừng đoạn ngập", "Rain! Slippery roads, watch for floods")), AMBER) }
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
        b.speed = (b.speed + acc * DT).max(-3.0);
        if !i.gas && !i.brake && was * b.speed <= 0.0 { b.speed = 0.0 }
        // Bán kính cua nở theo tốc độ: chạy nhanh thì khó bẻ gắt.
        let grip = 3.2 / (1.0 + (b.speed.abs() / 14.0).powi(2));
        // Vịn ga mà xe chưa lăn thì chống chân xoay được, khỏi kẹt đầu vào tường.
        let roll = (b.speed / 3.0).clamp(if i.gas { 0.4 } else { -1.0 }, 1.0);
        // Buông tay lái thì xe tự trả thẳng theo con đường gần hướng nhất (đường nào cũng dọc trục).
        let off = wrap(b.heading * 4.0) / 4.0;
        let w = match i.right as i32 - i.left as i32 {
            0 if off.abs() < 0.6 => -off * 4.0 * roll.max(0.0),
            0 => 0.0,
            side => side as f32 * grip * roll,
        };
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
        let (mut hit, mut what) = (0f32, ("Va quẹt", "Crash"));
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
        let map = &self.sim.map;
        let mut props = map.edge_at(self.me.pos).map_or(vec![], |(e, _)| map.props(e));
        props.extend(map.lamps(map.nearest_node(self.me.pos)).into_iter().map(|(p, _)| (p, Prop::Post)));
        for (p, prop) in props {
            let (touch, name) = match prop {
                Prop::Tree(_) => (self.me.overlap_disc(p, 0.25), ("Tông gốc cây", "Hit a tree")),
                Prop::Cart => (self.me.overlap_disc(p, 0.65), ("Tông xe hàng rong", "Hit a food cart")),
                Prop::Parked(b, _) => (self.me.overlap(&b), ("Tông xe đậu", "Hit a parked bike")),
                Prop::Post => (self.me.overlap_disc(p, 0.12), ("Tông cột đèn", "Hit a pole")),
                Prop::Person(_) => (self.me.overlap_disc(p, 0.25), ("Tông người đi bộ", "Hit a pedestrian")),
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
            self.runs[NO_BUMP] = 0;
            self.jolt = (hit / 12.0).min(1.0);
            let spill = hit * 0.02 * (1.0 - self.gear[2] * 0.2);
            for o in self.orders.iter_mut().filter(|o| o.carrying) { o.food = (o.food - spill).max(0.0) }
            if self.orders.iter().any(|o| o.carrying) {
                self.say(format!("{}! {}", t(what), t(("Món ăn bị đổ một ít", "Some food spilled"))), RED2);
            } else {
                self.say(format!("{}! {}", t(what), t(("Chạy cẩn thận", "Ride carefully"))), RED2);
            }
        }
    }

    /// Đổi chốt CSGT mỗi 45 giây.
    fn patrol(&mut self) {
        self.cop_timer -= DT;
        if self.cop_timer > 0.0 || self.lesson.is_some() { return }
        self.cop_timer = 45.0;
        self.sim.map.nodes.iter_mut().for_each(|n| n.police = false);
        self.cops.clear();
        let (from, most) = LEVELS[self.level].cops;
        while self.cops.len() < (from + self.done as usize / 2).min(most) {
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
            if from.dot(d) > 0.3 && !map.may_go(n, from, self.sim.time) { return Some(t(("vượt đèn đỏ", "running a red light"))) }
        }
        if self.me.speed < 2.0 { return None }
        if map.zone(p) == Zone::Walk { return Some(t(("chạy trên vỉa hè", "riding on the sidewalk"))) }
        let (e, axis) = map.edge_at(p)?;
        let (a, _) = map.ends(e);
        let along = d.dot(axis);
        let lat = (p - map.pos(a)).dot(right(axis)) * along.signum();
        (along.abs() > 0.7 && lat < -0.8).then_some(t(("đi ngược chiều", "riding the wrong way")))
    }

    fn police(&mut self) {
        let Some(why) = self.offence() else { return };
        let seen = self.cops.iter().any(|c| c.pos.distance(self.me.pos) < 20.0);
        if !seen || self.grace > 0.0 { return }
        self.money -= FINE;
        self.fines += 1;
        self.runs[NO_FINE] = 0;
        self.held = 3.0;
        self.grace = 9.0;
        self.say(format!("{} {}: {why}", t(("TOÉT! Phạt", "TWEET! Fined")), vnd(FINE)), RED2);
    }

    fn deliver(&mut self) {
        for mut o in std::mem::take(&mut self.orders) {
            if self.lesson.is_none() { o.left -= DT }
            let here = self.me.pos.distance(o.target()) <= REACH && self.me.speed.abs() <= 4.0;
            if o.left <= 0.0 {
                self.failed += 1;
                self.runs[NO_LATE] = 0;
                self.say(format!("{} {}", t(o.customer), t(("hủy đơn vì chờ quá lâu", "cancelled, waited too long"))), RED2);
            } else if !here {
                self.orders.push(o);
            } else if !o.carrying {
                o.carrying = true;
                self.say(t(("Đã nhận món, giao thôi!", "Got the food, go deliver!")), AMBER);
                self.orders.push(o);
            } else {
                let tip = (o.left / o.limit * 30.0) as i32;
                let got = ((o.pay + tip) as f32 * o.food) as i32;
                self.money += got;
                self.done += 1;
                let (got, tip) = (vnd(got), vnd(tip));
                self.say(if english() { format!("Delivered! +{got} (incl. {tip} tip)") } else { format!("Giao xong! +{got} (gồm {tip} tiền tip)") }, LIME2);
                for k in [DONE, NO_BUMP, NO_FINE, NO_LATE] { self.runs[k] += 1 }
                self.runs[WET] += (self.rain > 0.0) as u32;
                self.runs[EARLY] += (o.left >= o.limit * 0.5) as u32;
                if self.lesson.is_none() && !self.mission_done && self.runs[self.mission] >= MISSIONS[self.mission].1 {
                    self.mission_done = true;
                    self.money += self.bonus();
                    self.say(format!("{} +{}", t(("XONG NHIỆM VỤ!", "MISSION COMPLETE!")), vnd(self.bonus())), LIME2);
                }
            }
        }
        // Quen việc rồi thì nhận tới hai, ba đơn cùng lúc.
        let level = &LEVELS[self.level];
        while self.orders.len() < (1 + (self.done >= 2) as usize + (self.done >= 5) as usize).min(level.orders) {
            self.orders.push(new_order(&self.sim, self.me.pos, &self.orders, self.done, level));
        }
    }

    /// Lái theo hướng trên màn hình: bốn phím là hướng muốn chạy, buông hết thì thắng lại.
    pub fn by_screen(&self, i: &Input) -> Input {
        let (x, y) = (i.right as i32 - i.left as i32, i.brake as i32 - i.gas as i32);
        let b = &self.me;
        if (x, y) == (0, 0) { return Input { brake: b.speed > 0.3, horn: i.horn, ..Default::default() } }
        // Đường chạy chéo trên màn hình nên một phím hợp với hai hướng: lấy hướng gần đầu xe hơn.
        let d = [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y].into_iter()
            .filter(|d| (d.x - d.y) as i32 * x >= 0 && (d.x + d.y) as i32 * y >= 0)
            .max_by(|p, q| p.dot(b.dir()).total_cmp(&q.dot(b.dir())))
            .unwrap();
        let turn = wrap(d.y.atan2(d.x) - b.heading);
        // Vào cua thì tự giảm ga cho khỏi văng lên lề.
        let fast = turn.abs() > 0.5 && b.speed > 6.0;
        Input { gas: !fast, brake: fast, left: turn < -0.08, right: turn > 0.08, horn: i.horn }
    }

    /// Bot chạy đúng luật, dùng để test và chụp ảnh.
    pub fn bot(&self) -> Input {
        let map = &self.sim.map;
        let (p, t, d) = (self.me.pos, self.focus().target(), self.me.dir());
        let route = map.route(p, d, t);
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
            let b = route[0];
            match here {
                Some(e) => {
                    let (u, v) = map.ends(e);
                    let a = if b == u { v } else { u };
                    let ax = (map.pos(b) - map.pos(a)) / S;
                    let s = (p - map.pos(a)).dot(ax);
                    let line = S - STOP - s;
                    hold = line > -0.5 && line < 5.0 && !map.may_go(b, ax, self.sim.time);
                    lane(a, b, s + 5.0)
                }
                None => lane(b, route.get(1).copied().unwrap_or(if b == ta { tb } else { ta }), HW + 4.0),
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

/// Quãng đường phải chạy từ a tới b.
fn road(sim: &Sim, a: Vec2, b: Vec2) -> f32 {
    length(&sim.map.path(a, Vec2::ZERO, b))
}

/// Điểm sát lề của một đoạn đường bất kỳ, phải chạy từ lo tới hi mét mới tới.
fn curbside(sim: &Sim, from: Vec2, lo: f32, hi: f32) -> Vec2 {
    let es: Vec<usize> = sim.map.open_edges().collect();
    loop {
        let (a, b) = sim.map.ends(es[sim.pick(es.len())]);
        let ax = (sim.map.pos(b) - sim.map.pos(a)) / S;
        let side = if sim.pick(2) == 0 { 1.0 } else { -1.0 };
        let p = sim.map.pos(a) + ax * sim.rand(16.0, 34.0) + right(ax) * side * (HW - 1.0);
        if (lo..hi).contains(&road(sim, from, p)) { return p }
    }
}

/// `held` là các đơn đang nhận, `done` là số đơn đã giao: càng nhiều thì hẹn giờ càng gắt.
fn new_order(sim: &Sim, me: Vec2, held: &[Order], done: u32, level: &Level) -> Order {
    // Không trùng quán hay trùng khách với đơn đang nhận.
    let (shop, dish) = loop {
        let s = SHOPS[sim.pick(SHOPS.len())];
        if held.iter().all(|o| o.shop != s.0) { break s }
    };
    let customer = loop {
        let c = CUSTOMERS[sim.pick(CUSTOMERS.len())];
        if held.iter().all(|o| o.customer != c) { break c }
    };
    let from = curbside(sim, me, 30.0, 140.0);
    let to = curbside(sim, from, 75.0, 230.0);
    let trip = road(sim, from, to);
    let pace = (4.5 + done as f32 * 0.15).min(6.0);
    let limit = (30.0 + (road(sim, me, from) + trip) / pace + held.len() as f32 * 60.0) * level.time;
    Order { shop, dish, customer, from, to, pay: ((20.0 + trip / 5.0) * level.pay) as i32, limit, left: limit, food: 1.0, carrying: false }
}

/// Bớt vài đoạn đường để mỗi ca một bản đồ khác, vẫn không có đường cụt và đi đâu cũng tới.
fn close_streets(sim: &mut Sim) {
    let home = sim.map.edge_at(START).unwrap().0;
    let mut closed = 0;
    for _ in 0..60 {
        let roads: Vec<usize> = sim.map.open_edges().collect();
        let e = roads[sim.pick(roads.len())];
        let (a, b) = sim.map.ends(e);
        if e == home || sim.map.neighbors(a).len() < 3 || sim.map.neighbors(b).len() < 3 { continue }
        sim.map.edges[e].open = false;
        if sim.map.dists(&[(a, 0.0)]).contains(&f32::MAX) {
            sim.map.edges[e].open = true;
            continue;
        }
        closed += 1;
        if closed == 5 { return }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_law_abiding_rider_can_finish_orders_in_a_full_shift() {
        // Từng ca dao động mạnh theo seed nên xét tổng nhiều ca.
        let shifts: Vec<_> = (1..=8).map(|seed| std::thread::spawn(move || {
            let mut g = Game::new(seed, [0; 3], 1);
            while !g.over() {
                let i = g.bot();
                g.step(&i);
            }
            println!("đơn {} trễ {} tiền {} phạt {} va {} nhiệm vụ {} {}", g.done, g.failed, g.money, g.fines, g.bumps, g.mission, g.mission_done);
            (g.done, g.money)
        })).collect();
        let (done, money) = shifts.into_iter().map(|h| h.join().unwrap()).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        assert!(done >= 24, "8 ca chỉ giao được {done} đơn");
        assert!(money > 0);
    }

    #[test]
    fn offences_cost_money_only_when_an_officer_is_near() {
        for (near, fine) in [(true, FINE), (false, 0)] {
            let mut g = Game::new(5, [0; 3], 1);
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
        let mut g = Game::new(5, [0; 3], 1);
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
        let solid: [fn(&Prop) -> bool; 5] = [
            |p| matches!(p, Prop::Tree(_)), |p| matches!(p, Prop::Cart), |p| matches!(p, Prop::Parked(..)),
            |p| matches!(p, Prop::Post), |p| matches!(p, Prop::Person(_)),
        ];
        for is in solid {
            let mut g = Game::new(5, [0; 3], 1);
            g.orders[0].carrying = true;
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
            assert!(g.orders[0].food < 0.95);
        }
    }

    #[test]
    fn being_hit_while_stopped_or_from_behind_is_not_the_riders_fault() {
        // (tốc độ mình, tốc độ xe kia, xe kia ở phía trước?, có tính va quẹt không)
        for (mine, other, ahead, bump) in [(0.0, 8.0, false, 0), (4.0, 9.0, false, 0), (8.0, 0.0, true, 1)] {
            let mut g = Game::new(5, [0; 3], 1);
            g.orders[0].carrying = true;
            g.sim.agents.truncate(1);
            g.me = Bike::new(g.sim.map.pos(8) + vec2(20.0, 3.0), Vec2::X);
            g.me.speed = mine;
            let npc = &mut g.sim.agents[0].bike;
            *npc = Bike::new(g.me.pos + Vec2::X * if ahead { 1.4 } else { -1.4 }, Vec2::X);
            npc.speed = other;
            g.collide();
            assert_eq!(g.bumps, bump, "mình {mine}, xe kia {other}");
            assert_eq!(g.orders[0].food < 1.0, bump > 0);
        }
    }

    #[test]
    fn upgrades_make_the_bike_faster_and_the_box_safer() {
        let ride = |gear: Gear| {
            let mut g = Game::new(5, gear, 1);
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
            let mut g = Game::new(5, gear, 1);
            g.orders[0].carrying = true;
            g.sim.agents.truncate(1);
            let npc = g.sim.agents[0].bike;
            g.me = Bike::new(npc.pos - npc.dir() * 1.2, npc.dir());
            g.me.speed = 25.0;
            g.collide();
            g.orders[0].food
        };
        assert!(food([0; 3]) < food([0, 0, 3]) && food([0, 0, 3]) < 1.0);
    }

    #[test]
    fn rain_makes_roads_slippery_and_floods_only_the_low_ones() {
        let mut g = Game::new(5, [0; 3], 1);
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

    #[test]
    fn letting_go_straightens_the_bike_and_a_wall_never_traps_it() {
        let gas = Input { gas: true, ..Default::default() };
        let mut g = Game::new(5, [0; 3], 1);
        g.sim.agents.clear();
        g.me = Bike::new(START, Vec2::from_angle(0.4));
        g.me.speed = 6.0;
        for _ in 0..60 { g.drive(&gas) }
        assert!(g.me.heading.abs() < 0.03, "còn lệch {}", g.me.heading);
        assert_eq!(g.sim.map.zone(g.me.pos), Zone::Road);
        // Đâm thẳng góc vào tường nhà, vẫn vịn ga và bẻ lái để thoát ra.
        g.me = Bike::new(START + vec2(0.0, HW + SW - 3.2), Vec2::Y);
        for _ in 0..60 { g.drive(&gas) }
        let stuck = g.me.pos;
        for _ in 0..120 { g.drive(&Input { gas: true, left: true, ..Default::default() }) }
        assert!(g.me.pos.distance(stuck) > 2.0);
    }

    #[test]
    fn every_shift_has_its_own_connected_map() {
        let maps: Vec<Vec<usize>> = (1..=30).map(|seed| {
            let g = Game::new(seed, [0; 3], 1);
            let map = &g.sim.map;
            assert!(!map.dists(&[(0, 0.0)]).contains(&f32::MAX));
            assert!((0..map.nodes.len()).all(|n| map.neighbors(n).len() >= 2), "có đường cụt");
            map.open_edges().collect()
        }).collect();
        assert!(maps.windows(2).all(|w| w[0] != w[1]));
    }

    #[test]
    fn several_orders_are_carried_at_once_and_settled_separately() {
        let mut g = Game::new(5, [0; 3], 1);
        g.sim.agents.clear();
        g.done = 5;
        g.deliver();
        assert_eq!(g.orders.len(), 3);
        let far = g.me.pos + 60.0;
        for o in &mut g.orders { (o.from, o.to) = (g.me.pos, far) }
        g.deliver();
        assert!(g.orders.iter().all(|o| o.carrying));
        // Một đơn tới nơi, một đơn quá giờ, một đơn vẫn đang chở.
        g.orders[0].to = g.me.pos;
        g.orders[1].left = 0.0;
        let kept = g.orders[2].customer;
        g.deliver();
        assert_eq!((g.done, g.failed, g.orders.len()), (6, 1, 3));
        assert!(g.money > 0);
        assert_eq!(g.orders.iter().filter(|o| o.carrying).map(|o| o.customer).collect::<Vec<_>>(), [kept]);
    }

    #[test]
    fn a_mission_pays_once_and_a_streak_breaks_on_a_mistake() {
        let mut g = Game::new(5, [0; 3], 1);
        g.sim.agents.clear();
        g.mission = NO_LATE;
        let give = |g: &mut Game, late: bool| {
            g.orders.truncate(1);
            (g.orders[0].carrying, g.orders[0].to) = (true, g.me.pos);
            if late { g.orders[0].left = 0.0 }
            let before = g.money;
            g.deliver();
            g.money - before
        };
        for _ in 0..3 { give(&mut g, false); }
        give(&mut g, true);
        assert_eq!(g.runs[NO_LATE], 0);
        for _ in 0..3 { give(&mut g, false); }
        assert!(!g.mission_done);
        assert!(give(&mut g, false) > g.bonus());
        assert!(g.mission_done);
        let paid = g.orders[0].pay + 30;
        assert!(give(&mut g, false) <= paid, "chỉ thưởng một lần");
    }

    #[test]
    fn the_lesson_walks_through_every_step_without_time_or_police() {
        for seed in 1..=6 {
            let mut g = Game::lesson(seed, [0; 3]);
            let mut seen = vec![];
            for _ in 0..(600.0 / DT) as usize {
                if g.over() { break }
                if seen.last() != g.lesson.as_ref() { seen.extend(g.lesson) }
                let i = g.bot();
                g.step(&i);
                assert!(g.cops.is_empty() && g.rain == 0.0 && g.failed == 0);
            }
            assert!(g.over() && g.done == 1, "seed {seed} kẹt ở bước {:?}", g.lesson);
            assert_eq!(seen, [0, 1, 2, 3, 4]);
        }
    }

    #[test]
    fn harder_levels_are_busier_stricter_and_pay_more() {
        let start: Vec<_> = (0..3).map(|level| {
            let mut g = Game::new(5, [0; 3], level);
            g.patrol();
            (g.sim.agents.len(), g.cops.len(), g.orders[0].pay, -g.orders[0].limit as i32)
        }).collect();
        for w in start.windows(2) {
            let ((cars, cops, pay, hurry), next) = (w[0], w[1]);
            assert!(cars < next.0 && cops < next.1 && pay < next.2 && hurry < next.3, "{start:?}");
        }
    }

    #[test]
    fn screen_steering_goes_where_the_keys_point_and_stops_on_release() {
        let key = |k: &str| Input {
            gas: k.contains('W'), brake: k.contains('S'), left: k.contains('A'), right: k.contains('D'), horn: false,
        };
        // Từ mọi hướng, hai phím chỉ đúng một con đường; một phím thì rẽ sang đường gần hơn.
        for (from, keys, to) in [
            (Vec2::X, "SD", Vec2::X), (Vec2::X, "SA", Vec2::Y), (Vec2::X, "WD", -Vec2::Y), (Vec2::X, "WA", -Vec2::X),
            (Vec2::X, "D", Vec2::X), (Vec2::X, "W", -Vec2::Y), (Vec2::X, "A", Vec2::Y), (-Vec2::Y, "S", Vec2::X),
        ] {
            let mut g = Game::new(5, [0; 3], 1);
            g.sim.agents.clear();
            g.me = Bike::new(g.sim.map.pos(8), from);
            g.me.speed = 5.0;
            for _ in 0..90 {
                let i = g.by_screen(&key(keys));
                g.drive(&i);
            }
            assert!(g.me.dir().dot(to) > 0.99 && g.me.speed > 2.0, "{from} bấm {keys} ra {}", g.me.dir());
            for _ in 0..120 {
                let i = g.by_screen(&key(""));
                g.drive(&i);
            }
            assert_eq!(g.me.speed, 0.0);
        }
    }

    #[test]
    fn order_texts_fit_the_panel_in_both_languages() {
        let len = |s: &str| s.chars().count();
        for (shop, (vi, en)) in SHOPS { assert!(len(shop) <= 18 && len(vi) <= 18 && len(en) <= 18, "{shop}, {vi}, {en}") }
        for (vi, en) in CUSTOMERS { assert!(len(vi) <= 18 && len(en) <= 18, "{vi}, {en}") }
    }
}
