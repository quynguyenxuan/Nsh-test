# NetCare AI

Giao diện Rust dùng Native Shell và `nsh-ui`. Màn hình Tin nhắn có ba cột: hội thoại,
lịch sử tin nhắn và yêu cầu. Trên màn hình hẹp, ba cột chuyển thành các tab.

## Cấu trúc

| Thư mục | Vai trò |
| --- | --- |
| `extensions/<id>/` | Một crate và một executable Wasm cho mỗi trang hoặc thanh điều hướng `shell`. Mỗi extension xử lý sự kiện và sở hữu trạng thái của nó. |
| `extensions/components/` | Các thành phần danh sách và bố cục dùng chung giữa các extension. |
| `plugin-api/` | Hợp đồng `Frame → Reply`, builder UI kiểu NSH và ABI Wasm có phiên bản. |
| `ui-host/` | Chuyển cây UI sang component NSH, chuyển sự kiện và giữ trạng thái riêng theo extension. |
| `web/` | Tải từng `extensions/<id>.wasm` và chạy qua WebAssembly của trình duyệt; NSH render cây UI trả về. |
| `desktop/` | Nạp từng file `.wasm` bằng Wasmtime khi mở trang; module không có host imports, có giới hạn bộ nhớ và thời gian tính theo fuel. |
| `server/`, `rpc/` | Axum phục vụ app web và ConnectRPC cùng origin. |

Nội dung hội thoại, yêu cầu, phân ca và ticket hiện là dữ liệu mẫu trong extension;
trạng thái tương tác chỉ tồn tại trong phiên. API mẫu `Greet` và `/health` vẫn khả dụng.

## Chạy Web

Cần Rust 1.97+, [NSH CLI](https://nsh.dev/docs/installation) 0.11.1, C toolchain,
`clang`, `llvm-ar` và `protoc`. Chạy từ thư mục repo:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
cargo run --locked --release -p greet-server --bin pack-web
cargo run --locked --release -p greet-server
```

Mở <http://127.0.0.1:3000>. `APP_ADDR` đổi địa chỉ bind; `APP_WEB_DIR` đổi thư mục
assets (mặc định `dist/NetCare AI`).
`pack-web` build và chép từng extension vào `dist/NetCare AI/extensions/`, rồi nén
Brotli mức 11 ngay lúc build. Browser tải `shell.wasm` và `messages.wasm` lúc mở app,
khởi tạo hai module đó song song. Các trang khác tải khi mở lần đầu. Profile
`web-extension` tối ưu kích thước các module này. Axum dùng bản `.br`
khi client gửi `Accept-Encoding: br`, và có gzip hoặc file gốc làm phương án dự
phòng. Asset có hash được cache dài hạn; HTML được kiểm tra lại khi tải.
Nếu NSH báo runtime dùng một phiên bản `wasm-bindgen` khác, cài CLI theo phiên bản
NSH in ra.

### So sánh SSR và CSR

`/` là bản CSR. `/ssr` trả HTML của màn Tin nhắn từ hai extension Rust `shell`
và `messages`. HTML đọc được cả khi tắt JavaScript. Khi NSH dựng xong giao diện,
trình duyệt chuyển sang cùng bản tương tác và các module Wasm như ở `/`.

## Chạy Desktop

Trên Linux cần GTK 4.14+ và headers phát triển (`libgtk-4-dev` trên Ubuntu 24.04).

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked -p 'netcare-ext-*' --bins --release --target wasm32-unknown-unknown
cargo run --locked -p netcare-desktop --features gui
```

`NETCARE_PLUGINS` chỉ đến thư mục chứa các extension `.wasm`; mặc định là
`target/wasm32-unknown-unknown/release`. Có thể kiểm tra các module qua Wasmtime mà
không cần GTK:

```sh
cargo run --locked -p netcare-desktop -- shell messages dashboard complaints requests shifts tickets settings
```

## Thêm trang

1. Tạo crate `extensions/<id>/`. Viết hàm `pub fn render(frame: Frame) -> Reply`
   trong `src/lib.rs`. Hàm nhận sự kiện và trạng thái lần trước, rồi trả giao diện
   và trạng thái mới.
2. Trong `src/main.rs`, gọi `export_extension!` với hàm `render`, đặt tên bin là
   `<id>` và tên crate là `netcare-ext-<id>`. Cùng file `<id>.wasm` chạy được trên
   cả desktop và web; `pack-web` tự lấy các bin từ Cargo.
3. Thêm mục điều hướng trong `extensions/shell/src/lib.rs` rồi build lại.

Trong Wasm, `plugin_api::ui` cung cấp cú pháp builder tương tự NSH:

```rust
use plugin_api::ui::{button, text, view};

let ui = view()
    .app_class("gap-2 p-4")
    .child(text("NetCare AI"))
    .child(button().child("Refresh").on_press("refresh"));
```

Builder tạo cây UI có thể truyền qua ABI. Host dựng cây này bằng NSH và `nsh-ui`;
`on_press("refresh")` gửi sự kiện `refresh` về extension đã tạo nút.
