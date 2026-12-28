use netcare_extension_components::{Item, list};
use plugin_api::{Frame, Reply};

pub fn render(frame: Frame) -> Reply {
    list(
        frame,
        "Phân ca",
        "Lịch trực của nhóm hỗ trợ",
        &[
            Item {
                id: "CA-01",
                title: "Ca sáng · 06:00 – 14:00",
                detail: "Duy Tùng Nguyễn · Nhóm INF",
                status: "Đang trực",
            },
            Item {
                id: "CA-02",
                title: "Ca chiều · 14:00 – 22:00",
                detail: "Nguyễn Nhật Linh · Nhóm INF",
                status: "Lên lịch",
            },
            Item {
                id: "CA-03",
                title: "Ca đêm · 22:00 – 06:00",
                detail: "Nguyễn Minh Hiệp · Nhóm NOC",
                status: "Lên lịch",
            },
        ],
    )
}
