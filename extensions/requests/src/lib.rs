use netcare_extension_components::{Item, list};
use plugin_api::{Frame, Reply};

pub fn render(frame: Frame) -> Reply {
    list(
        frame,
        "Yêu cầu",
        "Danh sách yêu cầu dịch vụ và sự cố",
        &[
            Item {
                id: "1231",
                title: "Triển khai và thu hồi cáp tại NCC",
                detail: "NCC · Bố trí kỹ thuật viên và chuẩn bị vật tư tại Phòng Khánh Tiết.",
                status: "Chờ xử lý",
            },
            Item {
                id: "1230",
                title: "Kênh VAP gián đoạn",
                detail: "GDS – Hưng Yên · Xác minh và khôi phục kênh truyền.",
                status: "Đang xử lý",
            },
            Item {
                id: "1227",
                title: "Hỗ trợ di chuyển tại sân bay",
                detail: "Điều phối nhóm hỗ trợ tại sân bay.",
                status: "Chờ xử lý",
            },
        ],
    )
}
