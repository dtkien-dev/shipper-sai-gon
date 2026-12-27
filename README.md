# Shipper Sài Gòn

Game giao đồ ăn bằng xe máy, pixel art isometric, viết bằng Rust và macroquad.

![Ảnh game](docs/screenshot.png)

## Chạy

    cargo run --release
    cargo test --workspace

Điều khiển: W/S ga và phanh, A/D bẻ lái, SPACE bấm còi, ENTER bắt đầu.

Chụp ảnh khi bot tự chơi (10 giây rồi thoát): `PHO_DEMO=10:shot.png cargo run --release`

## Cấu trúc

- `pho/src/sim.rs`: mô phỏng giao thông không lane, không phụ thuộc cửa sổ.
- `pho/src/view.rs`: canvas pixel, phép chiếu isometric, vẽ xe và phố bằng code.
- `src/game.rs`: luật chơi, bot, test. `src/main.rs`: bàn phím, HUD, vòng lặp.

Phông VT323 theo giấy phép OFL (`pho/assets/OFL.txt`).

## Đã có

Ca 5 phút, nhận và giao món có hạn giờ, tiền tip, món hỏng khi va quẹt, CSGT phạt leo lề,
vượt đỏ và ngược chiều, còi, bản đồ nhỏ.

## Chưa có

Âm thanh, lưu điểm cao, nhiều đơn cùng lúc, nâng cấp xe, mưa ngập, va chạm với cây và xe đậu.
