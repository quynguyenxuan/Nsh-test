use netcare_extension_components::{Item, list};
use plugin_api::{Frame, Reply};

pub fn render(frame: Frame) -> Reply {
    list(
        frame,
        "Ticket",
        "Theo dõi công việc kỹ thuật theo ticket",
        &[
            Item {
                id: "TK-1682",
                title: "Xác minh tuyến VAP",
                detail: "Nhóm INF · Kiểm tra tín hiệu trên tuyến GDS – Hưng Yên.",
                status: "Đang xử lý",
            },
            Item {
                id: "TK-1678",
                title: "Chuẩn bị cáp và thiết bị cho NCC",
                detail: "Nhóm triển khai · Xác nhận danh sách vật tư.",
                status: "Chờ xử lý",
            },
        ],
    )
}
