//! Mô phỏng giao thông không lane. Không vẽ gì, nên test được không cần cửa sổ.
//! Đơn vị: mét, giây. Trục y hướng xuống nên bên phải của hướng d là (-d.y, d.x).
use macroquad::math::{vec2, Vec2};
use macroquad::rand::RandGenerator;

/// Khoảng cách giữa hai ngã tư.
pub const S: f32 = 50.0;
/// Nửa bề rộng lòng đường.
pub const HW: f32 = 5.0;
/// Bề rộng vỉa hè.
pub const SW: f32 = 3.5;
/// Vạch dừng cách tâm ngã tư.
pub const STOP: f32 = HW + 3.5;

pub fn right(d: Vec2) -> Vec2 {
    vec2(-d.y, d.x)
}

pub fn wrap(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

pub fn hash(a: i32, b: i32, c: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E3779B1) ^ (b as u32).wrapping_mul(0x85EBCA77) ^ (c as u32).wrapping_mul(0xC2B2AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A2D39);
    h ^ (h >> 15)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone {
    Road,
    Walk,
    Block,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Go {
    X,
    Y,
    Stop,
    Free,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Control {
    None,
    /// Đèn tự động, lệch pha theo giây.
    Timed(f32),
    /// Người điều khiển.
    Hand(Go),
}

#[derive(Clone, Copy)]
pub struct Node {
    pub control: Control,
    pub police: bool,
}

#[derive(Clone, Copy)]
pub struct Edge {
    pub open: bool,
    /// Đoạn trũng, ngập khi mưa lớn.
    pub low: bool,
}

/// Vật đứng yên trên vỉa hè, u32 là hạt giống để vẽ.
pub enum Prop {
    Tree(u32),
    Post,
    Cart,
    Parked(Bike, u32),
    Person(u32),
}

pub struct Map {
    pub nx: usize,
    pub ny: usize,
    pub nodes: Vec<Node>,
    /// nx*ny cạnh ngang (sang phải), rồi nx*ny cạnh dọc (xuống dưới).
    pub edges: Vec<Edge>,
}

impl Map {
    pub fn grid(nx: usize, ny: usize) -> Self {
        let mut edges = vec![Edge { open: false, low: false }; nx * ny * 2];
        for j in 0..ny {
            for i in 0..nx {
                edges[j * nx + i].open = i + 1 < nx;
                edges[nx * ny + j * nx + i].open = j + 1 < ny;
            }
        }
        Map { nx, ny, nodes: vec![Node { control: Control::None, police: false }; nx * ny], edges }
    }

    pub fn pos(&self, n: usize) -> Vec2 {
        vec2((n % self.nx) as f32, (n / self.nx) as f32) * S
    }

    /// Chỉ số cạnh nối hai ngã tư kề nhau.
    pub fn edge(&self, a: usize, b: usize) -> usize {
        let (a, b) = (a.min(b), a.max(b));
        if b == a + 1 { a } else { self.nx * self.ny + a }
    }

    pub fn ends(&self, e: usize) -> (usize, usize) {
        let n = self.nx * self.ny;
        if e < n { (e, e + 1) } else { (e - n, e - n + self.nx) }
    }

    /// Cạnh có nằm trong lưới không (kể cả khi chưa mở).
    pub fn valid(&self, e: usize) -> bool {
        let n = self.nx * self.ny;
        if e < n { e % self.nx + 1 < self.nx } else { e < 2 * n && (e - n) / self.nx + 1 < self.ny }
    }

    pub fn open_edges(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.edges.len()).filter(|&e| self.edges[e].open)
    }

    pub fn neighbors(&self, n: usize) -> Vec<usize> {
        let (i, j) = (n % self.nx, n / self.nx);
        let mut v = Vec::with_capacity(4);
        if i + 1 < self.nx { v.push(n + 1) }
        if i > 0 { v.push(n - 1) }
        if j + 1 < self.ny { v.push(n + self.nx) }
        if j > 0 { v.push(n - self.nx) }
        v.retain(|&m| self.edges[self.edge(n, m)].open);
        v
    }

    /// Ngã tư n có ít nhất một đường đang mở.
    pub fn linked(&self, n: usize) -> bool {
        let v = self.nx * self.ny;
        self.edges[n].open
            || self.edges[v + n].open
            || !n.is_multiple_of(self.nx) && self.edges[n - 1].open
            || n >= self.nx && self.edges[v + n - self.nx].open
    }

    pub fn nearest_node(&self, p: Vec2) -> usize {
        let i = (p.x / S).round().clamp(0.0, self.nx as f32 - 1.0) as usize;
        let j = (p.y / S).round().clamp(0.0, self.ny as f32 - 1.0) as usize;
        j * self.nx + i
    }

    /// Cạnh đang mở mà điểm p nằm trên (không tính trong lòng ngã tư), kèm hướng +x/+y của nó.
    pub fn edge_at(&self, p: Vec2) -> Option<(usize, Vec2)> {
        let n = self.pos(self.nearest_node(p));
        let (dx, dy) = ((p.x - n.x).abs(), (p.y - n.y).abs());
        if dx.min(dy) > HW + SW || dx.max(dy) <= HW {
            return None;
        }
        let (i, j) = (p.x / S, p.y / S);
        let (e, d) = if dx > dy {
            if i < 0.0 || i >= self.nx as f32 - 1.0 { return None }
            (j.round() as usize * self.nx + i as usize, Vec2::X)
        } else {
            if j < 0.0 || j >= self.ny as f32 - 1.0 { return None }
            (self.nx * self.ny + j as usize * self.nx + i.round() as usize, Vec2::Y)
        };
        self.edges[e].open.then_some((e, d))
    }

    /// Vật trên hai vỉa hè của cạnh e: hình vẽ và va chạm cùng lấy từ đây.
    pub fn props(&self, e: usize) -> Vec<(Vec2, Prop)> {
        let (a, b) = self.ends(e);
        let (o, d) = (self.pos(a), (self.pos(b) - self.pos(a)) / S);
        let mut out = vec![];
        for side in [-1.0f32, 1.0] {
            for i in 0..5 {
                let h = hash(e as i32, i, side as i32);
                let at = |s: f32, l: f32| o + d * s + right(d) * side * (HW + l);
                let s = 11.0 + i as f32 * 7.0;
                match h % 8 {
                    0..=3 => out.push((at(s, 0.8), Prop::Tree(h))),
                    4 => out.push((at(s, 0.7), Prop::Post)),
                    _ => {}
                }
                match (h >> 8) % 7 {
                    0 => out.push((at(s + 3.0, 2.8), Prop::Cart)),
                    1 | 2 => {
                        for q in 0..2 + (h >> 12) % 3 {
                            let mut b = Bike::new(at(s + 2.0 + q as f32 * 0.9, 2.6), right(d) * -side);
                            b.lean = 0.1;
                            out.push((b.pos, Prop::Parked(b, h.rotate_left(q * 5))));
                        }
                    }
                    3 | 4 => out.push((at(s + 2.0, 2.4), Prop::Person(h >> 3))),
                    _ => {}
                }
            }
        }
        out
    }

    pub fn zone(&self, p: Vec2) -> Zone {
        let node = self.nearest_node(p);
        let q = (p - self.pos(node)).abs();
        // Quanh ngã tư là hình vuông; ngoài ra là dải dọc theo cạnh.
        let mut d = if self.linked(node) { q.max_element() } else { f32::MAX };
        if self.edge_at(p).is_some() {
            d = d.min(q.min_element());
        }
        if d <= HW { Zone::Road } else if d <= HW + SW { Zone::Walk } else { Zone::Block }
    }

    pub fn go(&self, n: usize, t: f32) -> Go {
        match self.nodes[n].control {
            Control::None => Go::Free,
            Control::Hand(g) => g,
            Control::Timed(off) => match (t + off).rem_euclid(22.0) {
                x if x < 9.0 => Go::X,
                x if x < 11.0 => Go::Stop,
                x if x < 20.0 => Go::Y,
                _ => Go::Stop,
            },
        }
    }

    /// Hướng d có được đi qua ngã tư n lúc này không.
    pub fn may_go(&self, n: usize, d: Vec2, t: f32) -> bool {
        match self.go(n, t) {
            Go::Free => true,
            Go::Stop => false,
            Go::X => d.x.abs() > 0.5,
            Go::Y => d.y.abs() > 0.5,
        }
    }

    /// Quãng đường ngắn nhất từ mọi ngã tư tới các ngã tư gốc (kèm quãng cộng thêm), f32::MAX là không tới được.
    pub fn dists(&self, seeds: &[(usize, f32)]) -> Vec<f32> {
        // Bellman-Ford: đồ thị chỉ vài chục nút.
        let mut dist = vec![f32::MAX; self.nodes.len()];
        for &(n, d) in seeds { dist[n] = d }
        loop {
            let mut changed = false;
            for e in self.open_edges() {
                let (a, b) = self.ends(e);
                for (u, v) in [(a, b), (b, a)] {
                    if dist[v] < f32::MAX && dist[v] + S < dist[u] - 1e-3 {
                        dist[u] = dist[v] + S;
                        changed = true;
                    }
                }
            }
            if !changed { return dist }
        }
    }

    /// Các ngã tư lần lượt đi qua từ p tới t (t nằm trên một đoạn đường). Rỗng nếu cùng đoạn.
    /// `d` là hướng đầu xe, để không đổi ý quay đầu liên tục.
    pub fn route(&self, p: Vec2, d: Vec2, t: Vec2) -> Vec<usize> {
        let Some((te, _)) = self.edge_at(t) else { return vec![] };
        let (ta, tb) = self.ends(te);
        let last = |n: usize| self.pos(n).distance(t);
        let dist = self.dists(&[(ta, last(ta)), (tb, last(tb))]);
        let mut n = match self.edge_at(p) {
            Some((e, _)) if e == te => return vec![],
            Some((e, _)) => {
                let (a, b) = self.ends(e);
                let cost = |m: usize| {
                    let r = self.pos(m) - p;
                    dist[m] + r.length() - 12.0 * r.normalize_or_zero().dot(d)
                };
                if cost(a) < cost(b) { a } else { b }
            }
            None => self.nearest_node(p),
        };
        let mut out = vec![n];
        while !((n == ta || n == tb) && last(n) <= dist[n]) {
            let Some(m) = self.neighbors(n).into_iter().min_by(|&a, &b| dist[a].total_cmp(&dist[b])) else { break };
            if dist[m] >= dist[n] { break }
            n = m;
            out.push(n);
        }
        out
    }

    /// Đường đi từ p tới t dọc theo tim đường.
    pub fn path(&self, p: Vec2, d: Vec2, t: Vec2) -> Vec<Vec2> {
        let center = |q: Vec2| self.edge_at(q).map_or(self.pos(self.nearest_node(q)), |(e, axis)| {
            let o = self.pos(self.ends(e).0);
            o + axis * (q - o).dot(axis)
        });
        let mut out = vec![center(p)];
        out.extend(self.route(p, d, t).into_iter().map(|n| self.pos(n)));
        out.push(center(t));
        out
    }

    /// Cột đèn tín hiệu ở ngã tư n, kèm hướng xe mà nó điều khiển.
    pub fn lamps(&self, n: usize) -> Vec<(Vec2, Vec2)> {
        let c = self.pos(n);
        self.neighbors(n).into_iter().map(|m| {
            let d = (c - self.pos(m)) / S;
            (c + (right(d) - d) * (HW + 0.8), d)
        }).collect()
    }
}

pub fn length(path: &[Vec2]) -> f32 {
    path.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Dáng xe để vẽ; mô phỏng chỉ đọc pos/heading/speed.
#[derive(Clone, Copy)]
pub struct Bike {
    pub pos: Vec2,
    pub heading: f32,
    pub speed: f32,
    pub steer: f32,
    pub lean: f32,
}

impl Bike {
    pub fn new(pos: Vec2, d: Vec2) -> Self {
        Bike { pos, heading: d.y.atan2(d.x), speed: 0.0, steer: 0.0, lean: 0.0 }
    }
    pub fn dir(&self) -> Vec2 {
        Vec2::from_angle(self.heading)
    }
    pub fn vel(&self) -> Vec2 {
        self.dir() * self.speed
    }
    /// Quay đầu xe với tốc độ góc w, cập nhật tay lái và độ nghiêng cho mượt.
    pub fn turn(&mut self, w: f32, dt: f32) {
        self.heading = wrap(self.heading + w * dt);
        let k = (dt * 9.0).min(1.0);
        self.steer += ((w * 0.45).clamp(-0.7, 0.7) - self.steer) * k;
        self.lean += ((w * self.speed * 0.045).clamp(-0.45, 0.45) - self.lean) * k;
    }
    /// Khoảng chồng lấn với vật tròn bán kính r đứng yên tại q và hướng đẩy ra.
    pub fn overlap_disc(&self, q: Vec2, r: f32) -> Option<(f32, Vec2)> {
        [0.45, -0.45].into_iter()
            .map(|s| self.pos + self.dir() * s - q)
            .map(|d| (0.38 + r - d.length(), d.try_normalize().unwrap_or(-self.dir())))
            .filter(|x| x.0 > 0.0)
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }
    /// Khoảng chồng lấn giữa hai xe (mỗi xe là hai đĩa trước/sau) và hướng đẩy ra khỏi o.
    pub fn overlap(&self, o: &Bike) -> Option<(f32, Vec2)> {
        if self.pos.distance_squared(o.pos) > 4.0 { return None }
        let (a, b) = (self.dir() * 0.45, o.dir() * 0.45);
        let mut best: Option<(f32, Vec2)> = None;
        for p in [self.pos + a, self.pos - a] {
            for q in [o.pos + b, o.pos - b] {
                let d = p - q;
                let pen = 0.76 - d.length();
                if pen > best.map_or(0.0, |x| x.0) {
                    best = Some((pen, d.try_normalize().unwrap_or(right(self.dir()))));
                }
            }
        }
        best
    }
}

pub struct Agent {
    pub bike: Bike,
    pub look: u32,
    pub vmax: f32,
    /// Độ liều 0..1. Trên 0.7 (30% người lái) sẽ leo lề khi kẹt.
    pub nerve: f32,
    lane: f32,
    pub from: usize,
    pub to: usize,
    next: usize,
    pub wait: f32,
    pub curb: bool,
}

pub struct Sim {
    pub map: Map,
    pub agents: Vec<Agent>,
    /// Vật cản do game điều khiển: người chơi, CSGT.
    pub bodies: Vec<Bike>,
    pub time: f32,
    pub rng: RandGenerator,
    /// Mực nước ở các đoạn trũng, 0..1.
    pub flood: f32,
}

impl Sim {
    pub fn new(map: Map, seed: u64) -> Self {
        let rng = RandGenerator::new();
        rng.srand(seed);
        Sim { map, agents: vec![], bodies: vec![], time: 0.0, rng, flood: 0.0 }
    }

    pub fn rand(&self, lo: f32, hi: f32) -> f32 {
        self.rng.gen_range(lo, hi)
    }

    pub fn pick(&self, n: usize) -> usize {
        (self.rng.rand() as usize) % n
    }

    /// Thả một xe trên cạnh from→to, cách from s mét. False nếu chỗ đó đã có xe.
    pub fn spawn(&mut self, from: usize, to: usize, s: f32) -> bool {
        let d = (self.map.pos(to) - self.map.pos(from)) / S;
        let lane = self.rand(0.9, 4.2);
        let pos = self.map.pos(from) + d * s + right(d) * lane;
        let near = |b: &Bike| b.pos.distance_squared(pos) < 5.0;
        if self.agents.iter().any(|a| near(&a.bike)) || self.bodies.iter().any(near) {
            return false;
        }
        let mut bike = Bike::new(pos, d);
        bike.speed = 4.0;
        let mut a = Agent {
            bike,
            look: self.rng.rand(),
            vmax: self.rand(6.0, 9.5),
            nerve: self.rand(0.0, 1.0),
            lane,
            from,
            to,
            next: to,
            wait: 0.0,
            curb: false,
        };
        a.next = self.choose_next(from, to);
        self.agents.push(a);
        true
    }

    fn choose_next(&self, from: usize, at: usize) -> usize {
        let mut opts = self.map.neighbors(at);
        opts.retain(|&n| n != from);
        // Đi thẳng được ưu tiên gấp đôi.
        let straight = 2 * at as i64 - from as i64;
        if let Some(&n) = opts.iter().find(|&&n| n as i64 == straight) {
            opts.push(n);
        }
        if opts.is_empty() { from } else { opts[self.pick(opts.len())] }
    }

    /// Độ ngập tại p, 0..1: sâu nhất giữa đoạn trũng, vỉa hè cao nên luôn khô.
    pub fn water(&self, p: Vec2) -> f32 {
        if self.flood <= 0.0 { return 0.0 }
        let Some((e, d)) = self.map.edge_at(p).filter(|&(e, _)| self.map.edges[e].low) else { return 0.0 };
        let r = p - self.map.pos(self.map.ends(e).0);
        let s = r.dot(d);
        if r.dot(right(d)).abs() > HW { return 0.0 }
        self.flood * ((s.min(S - s) - STOP) / 7.0).clamp(0.0, 1.0)
    }

    /// CSGT ở ngã tư n có nhìn thấy điểm p không.
    pub fn watched(&self, n: usize, p: Vec2) -> bool {
        let r = p - self.map.pos(n);
        self.map.nodes[n].police && r.length() < 30.0
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        // Xếp theo x để mỗi xe chỉ phải xét những xe nằm trong một dải hẹp quanh nó.
        self.agents.sort_by(|a, b| a.bike.pos.x.total_cmp(&b.bike.pos.x));
        for k in 0..self.agents.len() {
            self.advance_route(k);
        }
        let plan: Vec<(f32, f32)> = (0..self.agents.len()).map(|k| self.decide(k)).collect();
        for (a, (dir, v)) in self.agents.iter_mut().zip(plan) {
            let b = &mut a.bike;
            let diff = wrap(dir - b.heading);
            let lim = 0.6 + b.speed * 0.6;
            b.turn((diff * 5.0).clamp(-lim, lim).clamp(-2.6, 2.6), dt);
            // Giảm ga trước khi vào cua.
            let v = v * diff.cos().max(0.3);
            b.speed += (v - b.speed).clamp(-9.0 * dt, 3.5 * dt);
            let p = b.pos + b.vel() * dt;
            if self.map.zone(p) != Zone::Block { b.pos = p } else { b.speed *= 0.5 }
            if b.speed < 0.5 { a.wait += dt } else { a.wait = (a.wait - 2.0 * dt).max(0.0) }
        }
        self.separate();
    }

    fn advance_route(&mut self, k: usize) {
        let a = &self.agents[k];
        let d = (self.map.pos(a.to) - self.map.pos(a.from)) / S;
        let s = (a.bike.pos - self.map.pos(a.from)).dot(d);
        if s < S - HW - 1.0 {
            return;
        }
        let (at, next) = (a.to, a.next);
        let after = self.choose_next(at, next);
        let a = &mut self.agents[k];
        (a.from, a.to, a.next, a.curb) = (at, next, after, false);
    }

    /// Chọn (hướng, tốc độ) tốt nhất cho xe k: thử nhiều phương án, chấm điểm từng cái.
    fn decide(&self, k: usize) -> (f32, f32) {
        let a = &self.agents[k];
        let me = &a.bike;
        let map = &self.map;
        let base = map.pos(a.from);
        let d = (map.pos(a.to) - base) / S;
        let s = (me.pos - base).dot(d);
        let line = S - STOP - s;
        let watched = self.watched(a.to, me.pos);

        let mut vlim = a.vmax * (1.0 - 0.45 * self.water(me.pos));
        let runs = a.nerve > 0.88 && a.wait > 4.0 && !watched;
        if line > -1.0 && !map.may_go(a.to, d, self.time) && !runs {
            vlim = vlim.min((8.0 * (line - 0.8).max(0.0)).sqrt());
        }
        let turning = a.next as i64 - a.to as i64 != a.to as i64 - a.from as i64;
        if turning && line < 6.0 || s < HW {
            vlim = vlim.min(5.5);
        }
        let curb = a.curb && !watched;
        let lane = if curb { HW + 1.7 } else { a.lane };
        let target = base + d * (s + 5.0) + right(d) * lane;
        let want = target - me.pos;
        let want = want.y.atan2(want.x);

        // Tính sẵn (vị trí, hướng, vận tốc) vì mỗi xe lân cận bị xét hàng chục lần.
        let from = self.agents.partition_point(|o| o.bike.pos.x < me.pos.x - 13.5);
        let near: Vec<(Vec2, Vec2, Vec2)> = self.agents.iter().enumerate().skip(from)
            .take_while(|(_, o)| o.bike.pos.x < me.pos.x + 13.5)
            .filter(|&(i, _)| i != k)
            .map(|(_, o)| &o.bike)
            .chain(&self.bodies)
            .filter(|o| o.pos.distance_squared(me.pos) < 180.0)
            .map(|o| (o.pos, o.dir(), o.vel()))
            .collect();
        // Chờ càng lâu càng chịu lách sát, nhờ vậy không kẹt vĩnh viễn.
        let squeeze = 1.0 - (a.wait / 25.0).min(0.45);
        let horizon = 2.6 - a.nerve;

        let mut best = (f32::MAX, me.heading, 0.0);
        for ang in [0.0, 0.2, -0.2, 0.45, -0.45, 0.8, -0.8, 1.25, -1.25] {
            let h = want + ang;
            let dir = Vec2::from_angle(h);
            for sp in [1.0, 0.6, 0.25, 0.0] {
                if sp == 0.0 && ang != 0.0 { continue }
                let v = vlim * sp;
                let vel = dir * v;
                let mut cost = ang.abs() * 0.7
                    + wrap(h - me.heading).abs() * 0.25
                    + (1.0 - v / a.vmax) * 1.3;
                if v > 0.05 {
                    let ahead = me.pos + dir * (v * 0.7).max(0.8);
                    cost += match map.zone(ahead) {
                        Zone::Block => 20.0,
                        Zone::Walk if curb || map.zone(me.pos) == Zone::Walk => 0.0,
                        Zone::Walk => 5.0,
                        Zone::Road => 0.0,
                    };
                    let rel = ahead - base;
                    let along = rel.dot(d);
                    if rel.dot(right(d)) < 0.3 && along > HW && along < S - HW {
                        cost += 2.2 - a.nerve;
                    }
                    let mut ttc = horizon;
                    for o in &near {
                        ttc = ttc.min(time_to_hit(me.pos, dir, vel, o, squeeze));
                    }
                    cost += 4.0 * (1.0 - ttc / horizon).powi(2);
                }
                if cost < best.0 { best = (cost, h, v) }
            }
        }
        (best.1, best.2)
    }

    fn separate(&mut self) {
        let n = self.agents.len();
        for i in 0..n {
            for j in i + 1..n {
                let (l, r) = self.agents.split_at_mut(j);
                let (a, b) = (&mut l[i], &mut r[0]);
                // Chạm nhau khi cách dưới 2 m; dư 2 m vì xe đã nhích đi từ lúc xếp.
                if b.bike.pos.x - a.bike.pos.x > 4.0 { break }
                let Some((pen, dir)) = a.bike.overlap(&b.bike) else { continue };
                if (a.bike.vel() - b.bike.vel()).length() > 6.0 {
                    a.bike.speed = 0.0;
                    b.bike.speed = 0.0;
                }
                shove(&self.map, a, dir * pen * 0.5);
                shove(&self.map, b, -dir * pen * 0.5);
            }
            for b in &self.bodies {
                if let Some((pen, dir)) = self.agents[i].bike.overlap(b) {
                    shove(&self.map, &mut self.agents[i], dir * pen);
                }
            }
        }
        // Kẹt đủ lâu và đủ liều thì leo lề, trừ khi CSGT đang nhìn.
        for k in 0..n {
            let a = &self.agents[k];
            let d = (self.map.pos(a.to) - self.map.pos(a.from)) / S;
            let s = (a.bike.pos - self.map.pos(a.from)).dot(d);
            let watched = self.watched(a.to, a.bike.pos);
            let climb = a.nerve > 0.7 && a.wait > 2.5 && s > HW + 2.0 && s < S - STOP - 5.0;
            let keep = a.curb && s < S - STOP - 1.0;
            self.agents[k].curb = (climb || keep) && !watched;
        }
    }
}

fn shove(map: &Map, a: &mut Agent, by: Vec2) {
    let p = a.bike.pos + by;
    if map.zone(p) != Zone::Block { a.bike.pos = p }
}

/// Bao lâu nữa thì chạm xe o nếu đi với vận tốc vel. Vùng an toàn là elip:
/// dài theo thân xe khi chạy song song, tròn hơn khi cắt ngang.
fn time_to_hit(pos: Vec2, f: Vec2, vel: Vec2, o: &(Vec2, Vec2, Vec2), squeeze: f32) -> f32 {
    let par = f.dot(o.1).abs();
    let (la, lb) = (1.4 + 0.6 * par, (1.4 - 0.5 * par) * squeeze);
    let to = |v: Vec2| vec2(v.dot(f) / la, v.dot(right(f)) / lb);
    let p = to(o.0 - pos);
    let v = to(vel - o.2);
    let pv = p.dot(v);
    if pv <= 0.0 { return f32::MAX }
    let c = p.length_squared() - 1.0;
    if c <= 0.0 { return 0.0 }
    let vv = v.length_squared();
    let disc = pv * pv - vv * c;
    if disc <= 0.0 { f32::MAX } else { (pv - disc.sqrt()) / vv }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cross(control: Control) -> Sim {
        let mut map = Map::grid(3, 3);
        for e in 0..map.edges.len() {
            let (a, b) = map.ends(e);
            map.edges[e].open &= a == 4 || b == 4;
        }
        map.nodes[4].control = control;
        Sim::new(map, 7)
    }

    /// Chạy ngã tư với dòng xe vào liên tục; trả về (số xe qua, chồng lấn sâu nhất, chờ lâu nhất).
    fn run(sim: &mut Sim, secs: f32, every: usize) -> (usize, f32, f32) {
        let (mut passed, mut pen, mut wait) = (0, 0f32, 0f32);
        for t in 0..(secs * 60.0) as usize {
            if t % every == 0 {
                let from = [1, 3, 5, 7][sim.pick(4)];
                sim.spawn(from, 4, 1.0);
            }
            sim.step(1.0 / 60.0);
            sim.agents.retain(|a| {
                let out = a.from == 4 && a.bike.pos.distance(vec2(S, S)) > 40.0;
                passed += out as usize;
                !out
            });
            for (i, a) in sim.agents.iter().enumerate() {
                wait = wait.max(a.wait);
                for b in &sim.agents[..i] {
                    if let Some((p, _)) = a.bike.overlap(&b.bike) { pen = pen.max(p) }
                }
            }
        }
        (passed, pen, wait)
    }

    #[test]
    fn traffic_flows_through_a_junction_without_jamming_or_overlapping() {
        for c in [Control::None, Control::Timed(0.0)] {
            let mut sim = cross(c);
            let (passed, pen, wait) = run(&mut sim, 120.0, 30);
            println!("{c:?}: qua {passed}, chồng {pen:.2} m, chờ {wait:.1}s, còn {}", sim.agents.len());
            assert!(passed > 180, "{c:?}: chỉ {passed} xe qua");
            assert!(pen < 0.45, "{c:?}: hai xe chồng nhau {pen} m");
            assert!(wait < 45.0, "{c:?}: có xe kẹt {wait} s");
        }
    }

    #[test]
    fn red_light_holds_and_police_keep_riders_off_the_curb() {
        let climbs = |police: bool| {
            let mut sim = cross(Control::Hand(Go::Stop));
            sim.map.nodes[4].police = police;
            let mut n = 0;
            for t in 0..60 * 40 {
                if t % 25 == 0 { sim.spawn(3, 4, 1.0); }
                sim.step(1.0 / 60.0);
                n = n.max(sim.agents.iter().filter(|a| a.curb && a.bike.pos.x > S - 28.0).count());
                if police {
                    assert!(sim.agents.iter().all(|a| a.from == 3), "vượt đỏ trước mặt CSGT");
                }
            }
            n
        };
        assert!(climbs(false) > 0);
        assert_eq!(climbs(true), 0);
    }

    #[test]
    fn routing_uses_only_open_roads() {
        let mut map = Map::grid(3, 2);
        let (from, to) = (vec2(0.0, 25.0), vec2(75.0, 4.0));
        assert_eq!(map.route(from, Vec2::ZERO, to), [0, 1]);
        assert_eq!(length(&map.path(from, Vec2::ZERO, to)), 100.0);
        let e = map.edge(0, 1);
        map.edges[e].open = false;
        assert_eq!(map.route(from, Vec2::ZERO, to), [3, 4, 1]);
        assert_eq!(map.route(vec2(60.0, 0.0), Vec2::X, to), []);
        assert_eq!(map.zone(vec2(25.0, 0.0)), Zone::Block);
        assert_eq!(map.zone(vec2(75.0, 2.0)), Zone::Road);
        assert_eq!(map.zone(vec2(75.0, 7.0)), Zone::Walk);
    }
}
