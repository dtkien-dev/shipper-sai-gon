<img src="web/icon.png" alt="Logo Shipper Sài Gòn" width="128">

# Shipper Sài Gòn

Game giao đồ ăn bằng xe máy, pixel art isometric, viết bằng Rust và macroquad.

Chơi ngay trên trình duyệt, máy tính hoặc điện thoại xoay ngang: https://dtkien-dev.github.io/shipper-sai-gon/

![Ảnh game](docs/screenshot.png)

## Chạy

    cargo run --release
    cargo test --workspace

Điều khiển: W/S ga và phanh, A/D bẻ lái, SPACE bấm còi, ENTER bắt đầu,
1/2/3 nâng cấp xe giữa các ca, ESC mở cài đặt (và tạm dừng).
Chuyển sang cửa sổ hoặc tab khác thì ca tự tạm dừng.
Trên màn hình cảm ứng, nút lái tự hiện từ lần chạm đầu tiên.

Chụp ảnh khi bot tự chơi (10 giây rồi thoát): `PHO_DEMO=10:shot.png cargo run --release`
(chế độ này không ghi đè tiến trình đã lưu).

Trên Linux, tiếng đi qua ALSA. Nếu game báo không mở được thiết bị âm thanh (hay gặp trên WSL),
cài `libasound2-plugins` để ALSA nói chuyện được với PulseAudio; không có thì game chạy không tiếng.

Tiến trình lưu ở `~/.local/share/shipper-sai-gon/save.txt` (Windows: `%APPDATA%`), trên web là localStorage.

## Bản web

    cargo build --release --target wasm32-unknown-unknown
    cp target/wasm32-unknown-unknown/release/shipper.wasm web/
    python3 -m http.server -d web

Đẩy lên `main` thì GitHub Actions chạy test, build và phát hành lên GitHub Pages.

## Cấu trúc

- `pho/src/sim.rs`: mô phỏng giao thông không lane, không phụ thuộc cửa sổ.
- `pho/src/view.rs`: canvas pixel, phép chiếu isometric, vẽ xe và phố bằng code.
- `src/game.rs`: luật chơi, bot, test. `src/main.rs`: bàn phím, HUD, vòng lặp.
- `pho/src/sound.rs`: tổng hợp tiếng máy, còi, tuýt còi bằng code, không có tệp âm thanh.
- `src/menu.rs`: logo, màn hình tiêu đề, hết ca, cài đặt, nút cảm ứng.
- `src/save.rs`: kỷ lục, tiền dành dụm, cấp độ xe, cài đặt.
- `web/`: trang chứa bản WebAssembly; `mq_js_bundle.js` lấy nguyên từ macroquad 0.4.16 (MIT/Apache-2.0),
  `icon.png` xuất từ hàm `emblem` trong `src/menu.rs`.

Phông VT323 theo giấy phép OFL (`pho/assets/OFL.txt`).

## Đã có

- Ca 5 phút, nhận và giao món có hạn giờ, tiền tip, món hỏng khi va quẹt.
- CSGT phạt leo lề, vượt đỏ và ngược chiều; còi; bản đồ nhỏ.
- Lái có độ trượt của lốp; tông cây, xe đậu, xe hàng rong thì dội lại và đổ món.
- Tiếng máy theo tốc độ, còi xe, tuýt còi khi bị phạt.
- Lưu kỷ lục, tiền dành dụm; nâng cấp máy, lốp, thùng giữa các ca.
- Cài đặt âm lượng còi, tiếng máy, rung màn hình, toàn màn hình.
- Mỗi ca một cơn mưa: đường trơn, đoạn trũng ngập làm xe chậm lại (màu xanh trên bản đồ nhỏ).

## Chưa có

Nhiều đơn cùng lúc, va chạm với cột đèn và người đi bộ, tiếng mưa và tiếng va chạm.
