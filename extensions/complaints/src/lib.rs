use netcare_extension_components::{Item, list};
use plugin_api::{Frame, Reply};

pub fn render(frame: Frame) -> Reply {
    list(
        frame,
        "Phàn nàn",
        "Theo dõi phản hồi cần xử lý",
        &[
            Item {
                id: "PN-120",
                title: "Kết nối thiếu ổn định",
                detail: "Daewoo · Kiểm tra chất lượng đường truyền và liên hệ khách hàng.",
                status: "Đang xử lý",
            },
            Item {
                id: "PN-118",
                title: "Phản hồi chậm",
                detail: "Mikazuki · Đã xác nhận lại thời gian phản hồi.",
                status: "Đã đóng",
            },
        ],
    )
}
