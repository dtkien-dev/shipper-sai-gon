<img src="web/icon.png" alt="Logo Shipper Sài Gòn" width="128">

# Shipper Sài Gòn

Game giao đồ ăn bằng xe máy, pixel art isometric, viết bằng Rust và macroquad.

Chơi ngay trên trình duyệt, máy tính hoặc điện thoại xoay ngang: https://dtkien-dev.github.io/shipper-sai-gon/

![Ảnh game](docs/screenshot.png)

## Chạy

    cargo run --release
    cargo test --workspace

Điều khiển: W/S ga và phanh, A/D bẻ lái (buông ra thì xe tự trả thẳng theo đường), SPACE bấm còi, ENTER bắt đầu,
1/2/3 nâng cấp xe giữa các ca, ESC mở cài đặt (và tạm dừng), H mở hướng dẫn và thông tin game, T xem thành tích.
Cài đặt có chọn tiếng Việt hoặc tiếng Anh và âm lượng.
Chuyển sang cửa sổ hoặc tab khác thì ca tự tạm dừng.
Lần đầu bấm chơi thì vào ca tập lái 5 bước (bỏ qua được); muốn tập lại thì bấm L ở màn hình chọn mức.
Bấm chơi thì chọn mức dễ, trung bình hoặc khó; mỗi mức có kỷ lục riêng.
Trong cài đặt có kiểu lái theo hướng màn hình: phím là hướng muốn chạy, buông ra là thắng.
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
- `src/goals.rs`: bảng nhiệm vụ, thành tích và các bước tập lái.
- `src/lang.rs`: chọn ngôn ngữ; câu chữ viết cặp (Việt, Anh) ngay tại chỗ dùng.
- `src/save.rs`: kỷ lục, tiền dành dụm, cấp độ xe, cài đặt.
- `web/`: trang chứa bản WebAssembly; `mq_js_bundle.js` lấy nguyên từ macroquad 0.4.16 (MIT/Apache-2.0),
  `icon.png` xuất từ hàm `emblem` trong `src/menu.rs`.

Phông VT323 theo giấy phép OFL (`pho/assets/OFL.txt`).

## Đã có

- Ca 5 phút, nhận và giao món có hạn giờ, tiền tip, món hỏng khi va quẹt.
- Ba mức độ khó: khác nhau về lượng xe, số chốt CSGT, hạn giờ, tiền công (bảng `LEVELS` trong `src/game.rs`).
- Giao xong 2 đơn thì nhận hai đơn cùng lúc, xong 5 đơn thì ba (mức dễ tối đa hai); đơn gấp nhất được dẫn đường.
- Mỗi ca một nhiệm vụ có thưởng, và 9 thành tích mở một lần, cũng có thưởng.
- Khó dần trong ca: giao càng nhiều thì đường càng đông, thêm chốt CSGT, hẹn giờ gắt hơn.
- Mỗi ca bớt vài đoạn đường khác nhau nên bản đồ không lặp lại.
- Dẫn đường bằng mũi tên sơn trên mặt đường và trên bản đồ nhỏ (xoay cùng hướng với cảnh, ô đỏ là CSGT).
- CSGT phạt leo lề, vượt đỏ và ngược chiều; còi.
- Lái có độ trượt của lốp; tông cây, cột đèn, người đi bộ, xe đậu, xe hàng rong thì dội lại và đổ món.
- Tiếng máy theo tốc độ, còi xe, tuýt còi khi bị phạt, tiếng va chạm, tiếng mưa.
- Lưu kỷ lục, tiền dành dụm; nâng cấp máy, lốp, thùng giữa các ca.
- Cài đặt ngôn ngữ, âm lượng còi và tiếng máy (nghe thử khi chỉnh), kiểu lái, rung màn hình, toàn màn hình.
- Mỗi ca một cơn mưa: đường trơn, đoạn trũng ngập làm xe chậm lại (màu xanh trên bản đồ nhỏ).
