//! Âm thanh tổng hợp bằng code lúc khởi động, không có tệp nào đi kèm.
use macroquad::audio::*;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

const RATE: f32 = 44100.0;
/// Bộ trộn của quad-snd nối vòng lặp sai nếu độ dài không chia hết cho 4096 khung.
const LOOP: usize = 4096 * 8;
/// Số bản thu tiếng máy từ garanti tới hết ga; giữa hai bản thì hòa âm lượng.
const REVS: usize = 10;

/// Máy không có thiết bị âm thanh: game chạy tiếp trong im lặng.
static MUTE: AtomicBool = AtomicBool::new(false);

pub struct Sounds {
    engine: Vec<(Sound, f32)>,
    rev: f32,
    pub horn: Sound,
    pub whistle: Sound,
    pub crash: Sound,
    rain: (Sound, f32),
}

/// Gọi trước khi mở cửa sổ. quad-snd panic trong luồng riêng (không tên) khi không mở được
/// thiết bị và không báo lại bằng cách nào khác.
pub fn mute_without_device() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if std::thread::current().name().is_some() { return hook(info) }
        MUTE.store(true, Relaxed);
        eprintln!("Không mở được thiết bị âm thanh, game sẽ chạy không tiếng.");
    }));
}

impl Sounds {
    pub async fn new() -> Self {
        let load = |v: Vec<f32>| async move { load_sound_from_bytes(&wav(&v)).await.expect("WAV tự tạo") };
        let mut engine = vec![];
        for i in 0..REVS {
            let s = load(engine_loop(i)).await;
            play_sound(&s, PlaySoundParams { looped: true, volume: 0.0 });
            engine.push((s, 0.0));
        }
        let rain = load(rain_loop()).await;
        play_sound(&rain, PlaySoundParams { looped: true, volume: 0.0 });
        Sounds {
            engine, rev: 0.0, rain: (rain, 0.0),
            horn: load(horn()).await, whistle: load(whistle()).await, crash: load(crash()).await,
        }
    }

    /// Vòng tua muốn có, 0 là garanti, 1 là hết ga. None là tắt máy. `loud` là âm lượng 0..1.
    pub fn engine(&mut self, rev: Option<f32>, loud: f32, dt: f32) {
        if MUTE.load(Relaxed) { return }
        self.rev += (rev.unwrap_or(0.0).clamp(0.0, 1.0) - self.rev) * (dt * 5.0).min(1.0);
        let at = self.rev * (REVS - 1) as f32;
        for (i, (s, now)) in self.engine.iter_mut().enumerate() {
            let near = (1.0 - (at - i as f32).abs()).max(0.0).sqrt();
            let vol = if rev.is_some() { near * loud * (0.22 + 0.2 * self.rev) } else { 0.0 };
            set_loop(s, now, vol);
        }
    }

    pub fn rain(&mut self, volume: f32) {
        if !MUTE.load(Relaxed) { set_loop(&self.rain.0, &mut self.rain.1, volume) }
    }
}

/// Chỉ gửi lệnh khi nghe ra khác biệt.
fn set_loop(s: &Sound, now: &mut f32, vol: f32) {
    if (vol - *now).abs() > 0.01 || vol == 0.0 && *now > 0.0 {
        set_sound_volume(s, vol);
        *now = vol;
    }
}

pub fn play(s: &Sound, volume: f32) {
    if volume > 0.0 && !MUTE.load(Relaxed) { play_sound(s, PlaySoundParams { looped: false, volume }) }
}

fn noise(i: usize) -> f32 {
    crate::sim::hash(i as i32, 17, 3) as f32 / u32::MAX as f32 * 2.0 - 1.0
}

/// Xe số một xi-lanh: mỗi nhịp nổ là một tiếng "bịch" tắt nhanh kèm chút xì hơi.
fn engine_loop(i: usize) -> Vec<f32> {
    let hz = 26.0 * 4.5f32.powf(i as f32 / (REVS - 1) as f32);
    // Tròn số nhịp trong vòng lặp thì chỗ nối không lụp bụp.
    let beats = (hz * LOOP as f32 / RATE).round();
    (0..LOOP).map(|n| {
        let x = (n as f32 * beats / LOOP as f32).fract();
        let thump = (TAU * 3.0 * x).sin() * (-5.0 * x).exp() + 0.5 * (TAU * 7.0 * x).sin() * (-9.0 * x).exp();
        let hiss = noise(n) * 0.25 * (TAU * 0.5 * x).sin() * (-6.0 * x).exp();
        0.75 * (thump + hiss)
    }).collect()
}

/// Các tiếng kêu nối nhau, mỗi tiếng (bắt đầu, kết thúc) tính bằng giây, đầu cuối được vuốt mềm.
fn bursts(times: &[(f32, f32)], f: impl Fn(f32, usize) -> f32) -> Vec<f32> {
    let end = times.last().unwrap().1;
    (0..(end * RATE) as usize).map(|n| {
        let t = n as f32 / RATE;
        let env = times.iter().map(|&(a, b)| ((t - a).min(b - t) / 0.012).clamp(0.0, 1.0)).fold(0.0, f32::max);
        env * f(t, n)
    }).collect()
}

/// "Bíp bíp": hai nốt chói chồng nhau.
fn horn() -> Vec<f32> {
    bursts(&[(0.0, 0.16), (0.22, 0.45)], |t, _| {
        [415.0, 523.0].iter().flat_map(|hz| [1.0, 2.0, 3.0, 5.0].map(|k| (TAU * hz * k * t).sin() / k)).sum::<f32>() * 0.25
    })
}

/// "Toét toéééét": viên bi trong còi làm tiếng rung nhanh cả cao độ lẫn độ lớn.
fn whistle() -> Vec<f32> {
    bursts(&[(0.0, 0.18), (0.26, 0.95)], |t, n| {
        let ball = (TAU * 36.0 * t).sin();
        let tone = (TAU * 2650.0 * t + 3.0 * ball).sin() + 0.25 * (TAU * 5300.0 * t + 6.0 * ball).sin();
        (0.7 + 0.3 * ball) * (0.65 * tone + 0.08 * noise(n))
    })
}

/// Tiếng mưa rào: nhiễu đã lọc bớt tiếng chói. Lọc hai vòng rồi lấy vòng sau để chỗ nối liền mạch.
fn rain_loop() -> Vec<f32> {
    let n = LOOP * 4;
    let mut low = 0.0;
    let mut v: Vec<f32> = (0..n * 2).map(|i| {
        low += (noise(i % n) - low) * 0.35;
        0.8 * low
    }).collect();
    v.split_off(n)
}

/// "Rầm": tiếng thịch trầm xuống kèm tiếng nhựa vỡ.
fn crash() -> Vec<f32> {
    bursts(&[(0.0, 0.4)], |t, n| {
        0.6 * (TAU * (110.0 * t - 90.0 * t * t)).sin() * (-9.0 * t).exp() + 0.4 * noise(n) * (-16.0 * t).exp()
    })
}

/// WAV PCM 16 bit một kênh.
fn wav(v: &[f32]) -> Vec<u8> {
    let size = v.len() as u32 * 2;
    let mut o = Vec::with_capacity(44 + size as usize);
    o.extend(b"RIFF");
    o.extend((36 + size).to_le_bytes());
    o.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    o.extend((RATE as u32).to_le_bytes());
    o.extend((RATE as u32 * 2).to_le_bytes());
    o.extend(b"\x02\0\x10\0data");
    o.extend(size.to_le_bytes());
    o.extend(v.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_loops_have_no_click_and_nothing_clips() {
        for i in 0..REVS {
            let v = engine_loop(i);
            assert_eq!(v.len() % 4096, 0);
            assert!((v[0] - v[LOOP - 1]).abs() < 0.05, "bản {i} hở ở chỗ nối");
        }
        assert_eq!(rain_loop().len() % 4096, 0);
        for v in [engine_loop(0), engine_loop(REVS - 1), horn(), whistle(), rain_loop(), crash()] {
            let peak = v.iter().fold(0f32, |m, s| m.max(s.abs()));
            assert!((0.3..=1.0).contains(&peak), "đỉnh {peak}");
        }
    }
}
