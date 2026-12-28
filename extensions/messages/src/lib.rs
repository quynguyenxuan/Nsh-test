use plugin_api::{
    Choice, Frame, Node, Reply,
    ui::{button, input, scroll, text, view},
};
use serde::{Deserialize, Serialize};

struct Chat {
    initials: &'static str,
    name: &'static str,
    preview: &'static str,
    date: &'static str,
    requests: u16,
    group: bool,
    priority: bool,
}

const CHATS: &[Chat] = &[
    Chat {
        initials: "CC",
        name: "CC - INF",
        preview: "Bạn: Em thấy up rồi anh nhé",
        date: "23/10",
        requests: 159,
        group: true,
        priority: true,
    },
    Chat {
        initials: "DA",
        name: "Daewoo - NetNam Support",
        preview: "Bạn: Vâng ạ",
        date: "23/10",
        requests: 35,
        group: true,
        priority: true,
    },
    Chat {
        initials: "IC",
        name: "[CC test] - Pullman NB",
        preview: "Đêm thứ 2, thứ 3 tới bên khách sạn…",
        date: "23/10",
        requests: 55,
        group: true,
        priority: true,
    },
    Chat {
        initials: "IT",
        name: "[Test AI CCSD - VIP]",
        preview: "Bạn: anh đang bị chậm mạng nào ạ nhỉ?",
        date: "23/10",
        requests: 136,
        group: true,
        priority: true,
    },
    Chat {
        initials: "IS",
        name: "Support · LIT NetNam",
        preview: "@Nguyen Van Chinh ok anh ạ",
        date: "22/10",
        requests: 16,
        group: true,
        priority: false,
    },
    Chat {
        initials: "IN",
        name: "InterConHN - NetNam support",
        preview: "Tks e",
        date: "22/10",
        requests: 8,
        group: true,
        priority: false,
    },
    Chat {
        initials: "MI",
        name: "Mikazuki - NETNAM Support",
        preview: "Dạ, em cảm ơn ạ",
        date: "21/10",
        requests: 5,
        group: true,
        priority: false,
    },
    Chat {
        initials: "CL",
        name: "Clark - NetNam support",
        preview: "Bạn: bên e xử lí xong rồi ạ",
        date: "21/10",
        requests: 6,
        group: true,
        priority: false,
    },
    Chat {
        initials: "PA",
        name: "Park Royal_NetNam",
        preview: "Điện thoại của a cũng vừa lại phải login",
        date: "19/10",
        requests: 27,
        group: true,
        priority: false,
    },
    Chat {
        initials: "DO",
        name: "Dorco Hưng Yên - NetNam",
        preview: "Bạn: Còn nếu cần SNMP hay địa chỉ IP…",
        date: "19/10",
        requests: 10,
        group: true,
        priority: false,
    },
    Chat {
        initials: "AN",
        name: "Nguyễn Minh Hiệp",
        preview: "Mai anh hỗ trợ kiểm tra nhé",
        date: "18/10",
        requests: 2,
        group: false,
        priority: false,
    },
];

const REQUESTS: &[(&str, &str, &str, &str)] = &[
    (
        "1231",
        "Triển khai và thu hồi cáp tại NCC",
        "98%",
        "Khách hàng đề nghị hỗ trợ triển khai cáp cho sự kiện NCC tại Phòng Khánh Tiết và Phòng Kinh Khánh Tiết. Cần bố trí nhân sự lúc 9h30.",
    ),
    (
        "1230",
        "Kênh VAP gián đoạn",
        "78%",
        "Khách hàng đề nghị kiểm tra kênh VAP trên tuyến từ GDS về Hưng Yên. Cần xác minh trạng thái kênh và khôi phục nếu sự cố còn tiếp diễn.",
    ),
    (
        "1228",
        "Kênh VAP gián đoạn",
        "79%",
        "Khách hàng phản ánh kênh VAP đang down và đề nghị INF kiểm tra. Chưa có thông tin về mã dịch vụ hoặc mức độ ảnh hưởng thực tế.",
    ),
    (
        "1227",
        "Hỗ trợ di chuyển tại sân bay",
        "94%",
        "Khách hàng thông báo cần hỗ trợ di chuyển tại sân bay và đề nghị nhóm hỗ trợ phối hợp.",
    ),
];

#[derive(Deserialize, Serialize)]
struct State {
    chat: usize,
    filter: usize,
    query: String,
    tab: usize,
    expanded: Option<usize>,
    incidents: bool,
    #[serde(default)]
    service_only: bool,
    #[serde(default)]
    details: Option<usize>,
    mobile: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            chat: 0,
            filter: 0,
            query: String::new(),
            tab: 1,
            expanded: None,
            incidents: false,
            service_only: false,
            details: None,
            mobile: 0,
        }
    }
}

pub fn render(frame: Frame) -> Reply {
    render_inbox(frame, false)
}

pub fn render_mobile(frame: Frame) -> Reply {
    render_inbox(frame, true)
}

fn render_inbox(frame: Frame, telegram_style: bool) -> Reply {
    let mut state: State = serde_json::from_value(frame.state).unwrap_or_default();
    if let Some(event) = frame.event {
        let (action, index) = event.id.split_once(':').unwrap_or((&event.id, ""));
        let index = index.parse::<usize>().unwrap_or_default();
        match action {
            "chat" if index < CHATS.len() => {
                state.chat = index;
                state.mobile = 1;
                state.expanded = None;
                state.details = None;
            }
            "filter" if index < 4 => state.filter = index,
            "search" => state.query = event.value,
            "tab" if index < 5 => state.tab = index,
            "expand" if index < REQUESTS.len() => {
                state.expanded = (state.expanded != Some(index)).then_some(index)
            }
            "request-filter" if matches!(event.value.as_str(), "all" | "incidents" | "service") => {
                state.incidents = event.value == "incidents";
                state.service_only = event.value == "service";
            }
            "incidents" => {
                state.incidents = !state.incidents;
                state.service_only = false;
            }
            "details" if index < REQUESTS.len() => state.details = Some(index),
            "close-details" => state.details = None,
            "mobile" if index < 3 => state.mobile = index,
            _ => {}
        }
    }
    let mobile: Vec<_> = ["Hội thoại", "Tin nhắn", "Yêu cầu"]
        .into_iter()
        .enumerate()
        .map(|(i, label)| {
            if telegram_style {
                folder_tab(label, &format!("mobile:{i}"), i == state.mobile)
            } else {
                tab(label, &format!("mobile:{i}"), i == state.mobile)
            }
        })
        .collect();
    let mut screen = view()
        .app_class("min-h-0 flex-1")
        .child(
            view()
                .app_class(if telegram_style {
                    "flex-row border-b border-[#e6ebf0] bg-white max-lg:flex max-lg:flex-row lg:hidden"
                } else {
                    "flex-row gap-1 border-b border-slate-200 bg-white p-1 max-lg:flex max-lg:flex-row lg:hidden"
                })
                .children(mobile),
        )
        .child(
            view()
                .app_class("min-h-0 flex-1 flex-row")
                .child(inbox(&state, telegram_style))
                .child(conversation(&state, telegram_style))
                .child(request_panel(&state)),
        );
    if let Some(&(id, title, score, description)) =
        state.details.and_then(|index| REQUESTS.get(index))
    {
        screen = screen.child(Node::Dialog {
            title: format!("#{id} {title}"),
            description: description.into(),
            close_label: "Đóng".into(),
            close_action: "close-details".into(),
            children: vec![
                text(format!("Độ tin cậy AI: {score}")).build(),
                text("Nguồn: Zalo · SLA: chưa xác định").build(),
            ],
        });
    }
    Reply::new(state, screen)
}

fn inbox(state: &State, telegram_style: bool) -> Node {
    let needle = state.query.trim().to_lowercase();
    let chats: Vec<_> = CHATS
        .iter()
        .enumerate()
        .filter(|(_, chat)| {
            let matches_filter = match state.filter {
                1 => !chat.group,
                2 => chat.group,
                3 => chat.priority,
                _ => true,
            };
            matches_filter && (chat.name.to_lowercase().contains(&needle) || chat.preview.to_lowercase().contains(&needle))
        })
        .map(|(i, chat)| {
            if telegram_style {
                return mobile_chat_row(chat, i);
            }
            let style = if state.chat == i {
                "border-b border-[#c9e1ed] bg-[#dceef7] p-2"
            } else {
                "border-b border-slate-100 bg-white p-2"
            };
            view()
                .app_class(style)
                .child(
                    view().app_class("flex-row items-center gap-2").child(avatar(chat.initials, "#70b995")).child(
                        view()
                            .app_class("min-w-0 flex-1")
                            .child(
                                view()
                                    .app_class("flex-row items-center gap-1")
                                    .child(
                                        button()
                                            .app_class("h-7 min-w-0 flex-1 justify-start rounded bg-transparent px-1 text-xs font-semibold text-[#164a63] hover:bg-sky-100")
                                            .child(chat.name)
                                            .on_press(format!("chat:{i}")),
                                    )
                                    .child(text(chat.date).app_class("text-[10px] text-slate-500")),
                            )
                            .child(text(chat.preview).app_class("text-xs text-slate-600"))
                            .child(
                                view()
                                    .app_class("mt-1 flex-row flex-wrap gap-1")
                                    .child(badge(if chat.priority { "VIP" } else { "Normal" }, true))
                                    .child(badge(&format!("{} Request mở", chat.requests), false)),
                            ),
                    ),
                )
                .build()
        })
        .collect();
    let count = chats.len();
    let filters: Vec<_> = ["Tất cả", "Cá nhân", "Nhóm", "Ưu tiên"]
        .into_iter()
        .enumerate()
        .map(|(i, title)| {
            if telegram_style {
                folder_tab(title, &format!("filter:{i}"), state.filter == i)
            } else {
                tab(title, &format!("filter:{i}"), state.filter == i)
            }
        })
        .collect();
    view()
        .app_class(if state.mobile == 0 {
            "min-h-0 w-full flex-col bg-white lg:w-1/4 xl:w-[21%] lg:shrink-0 border-r border-slate-200"
        } else {
            "hidden min-h-0 w-full flex-col bg-white lg:flex lg:flex-col lg:w-1/4 xl:w-[21%] lg:shrink-0 border-r border-slate-200"
        })
        .child(
            view()
                .app_class(if telegram_style { "shrink-0 gap-2 bg-white px-3 pt-3" } else { "shrink-0 gap-2 border-b border-slate-200 bg-[#f6f8fa] px-2 py-2" })
                .child(
                    input()
                        .app_class(if telegram_style { "h-10 rounded-xl border-transparent bg-[#edf2f6] text-sm" } else { "h-8 bg-white" })
                        .accessibility_label("Tìm hội thoại")
                        .placeholder("⌕  Tìm theo tên, nội dung tin nhắn…")
                        .default_value(&state.query)
                        .on_submit("search"),
                )
                .children((!telegram_style).then(||
                    view()
                        .app_class("flex-row justify-between px-1")
                        .child(text("Chưa đọc 0").app_class("text-[11px] text-slate-500"))
                        .child(text("Chưa rep 0").app_class("text-[11px] text-slate-500")).build()
                ))
                .child(view().app_class(if telegram_style { "flex-row border-b border-[#e6ebf0]" } else { "flex-row gap-1 rounded-lg bg-[#eaf0f4] p-1" }).children(filters))
                .children((!telegram_style).then(|| text(format!("{count} hội thoại")).app_class("px-1 text-[11px] text-slate-500").build())),
        )
        .child(scroll().app_class("min-h-0 flex-1").children(if count == 0 {
            vec![text("Không tìm thấy hội thoại.").app_class("p-4 text-sm text-slate-500").build()]
        } else {
            chats
        }))
        .build()
}

fn conversation(state: &State, telegram_style: bool) -> Node {
    let chat = &CHATS[state.chat.min(CHATS.len() - 1)];
    let messages = if state.chat == 0 {
        vec![
            message(
                "NT",
                "Duy Tùng Nguyễn",
                "Anh xem giúp em kênh VAP với nhé.",
                "08:17",
                Some("↳ Trả lời Nguyễn Nhật Linh · Kênh VAP vừa báo down."),
                "#5195c9",
            ),
            message(
                "NT",
                "Duy Tùng Nguyễn",
                "Check kênh VAP giúp A @Nguyễn Nhật Linh",
                "11:33",
                None,
                "#5195c9",
            ),
            message(
                "LN",
                "Nguyễn Nhật Linh",
                "@Duy Tùng Nguyễn  Up rồi a nhé",
                "11:35",
                Some("↳ Trả lời Duy Tùng Nguyễn · Check kênh VAP giúp A"),
                "#e5a024",
            ),
            text("──────────  25/10/2026 15:18  ──────────")
                .app_class("text-center text-[11px] text-slate-500")
                .build(),
            message(
                "HM",
                "Nguyễn Minh Hiệp",
                "A @Duy Tùng Nguyễn ơi e vừa tạo task triển khai cáp cho sự kiện ở NCC sáng ngày mai, anh hỗ trợ CC task này nhé.",
                "15:18",
                Some("▧  Không tải được ảnh đính kèm"),
                "#459f95",
            ),
        ]
    } else {
        vec![message(
            chat.initials,
            chat.name,
            chat.preview,
            chat.date,
            None,
            "#70b995",
        )]
    };
    view()
        .app_class(if state.mobile == 1 {
            "min-h-0 min-w-0 flex-1 flex-col bg-[#eef2f5]"
        } else {
            "hidden min-h-0 min-w-0 flex-1 flex-col bg-[#eef2f5] lg:flex lg:flex-col"
        })
        .child(
            view()
                .app_class("shrink-0 flex-row items-center gap-3 border-b border-slate-200 bg-white px-4 py-3")
                .child(avatar(chat.initials, "#70b995"))
                .child(
                    view()
                        .app_class("flex-1 gap-1")
                        .child(
                            view()
                                .app_class("flex-row flex-wrap items-center gap-2")
                                .child(text(chat.name).app_class("text-base font-semibold text-slate-900"))
                                .child(badge(if chat.group { "Nhóm" } else { "Cá nhân" }, false))
                                .child(badge("Chưa phân loại", false)),
                        )
                        .child(text("Gửi bằng: NetNam Hà Nội  ⌄").app_class("text-xs text-slate-500")),
                )
                .child(text("⌕   ⋮").app_class("text-lg text-slate-500")),
        )
        .child(
            view()
                .app_class("shrink-0 border-b border-[#d8dfe5] bg-[#f7f8f9] px-4 py-2")
                .child(text("ⓘ  Nick đã bị xóa — chỉ xem lại lịch sử").app_class("text-xs font-semibold text-slate-700"))
                .child(text("Kết nối lại nick này để gửi/nhận tin trở lại.").app_class("pl-4 text-[11px] text-slate-500")),
        )
        .child(scroll().app_class(if telegram_style { "min-h-0 flex-1 gap-3 bg-linear-to-b from-[#dcebdc] to-[#e8f1df] p-3" } else { "min-h-0 flex-1 gap-5 bg-linear-to-b from-[#edf1f4] to-[#e4ecf0] p-4" }).children(messages))
        .child(
            view()
                .app_class("shrink-0 items-center border-t border-slate-200 bg-white px-3 py-3")
                .children((!telegram_style).then(|| text("☺    ▧    ⌕    ▣    T    ◷    ⚡").app_class("w-full pb-2 text-sm text-slate-500").build()))
                .child(
                    text("Riêng tư — chỉ chính chủ nick gửi được tin")
                        .app_class(if telegram_style { "rounded-full bg-[#edf2f6] px-3 py-2 text-xs text-[#6a7986]" } else { "rounded-full border border-orange-200 bg-orange-50 px-3 py-2 text-xs font-semibold text-amber-800" }),
                ),
        )
        .build()
}

fn mobile_chat_row(chat: &Chat, index: usize) -> Node {
    const COLORS: [&str; 5] = ["#5c9dce", "#61a779", "#e6a252", "#a58bd3", "#54aeb0"];
    view().app_class("flex-row items-center gap-3 bg-white px-3")
        .child(text(chat.initials).app_class(format!("h-12 w-12 shrink-0 rounded-full bg-[{}] pt-3 text-center text-sm font-semibold text-white", COLORS[index % COLORS.len()])))
        .child(view().app_class("min-w-0 flex-1 border-b border-[#edf0f3] py-2")
            .child(view().app_class("flex-row items-center justify-between gap-2")
                .child(button().app_class("h-7 min-w-0 flex-1 justify-start bg-transparent px-0 text-sm font-semibold text-[#17212b]").child(chat.name).on_press(format!("chat:{index}")))
                .child(text(chat.date).app_class("text-[11px] text-[#748391]")))
            .child(view().app_class("flex-row items-center justify-between gap-2")
                .child(text(chat.preview).app_class("min-w-0 flex-1 text-xs text-[#748391]"))
                .child(text(chat.requests.to_string()).app_class("rounded-full bg-[#e9f4fc] px-2 py-0.5 text-[10px] font-semibold text-[#2481cc]"))))
        .build()
}

fn folder_tab(label: &str, action: &str, active: bool) -> Node {
    button().app_class(if active {
        "h-10 flex-1 rounded-none border-b-2 border-[#2481cc] bg-transparent px-1 text-xs font-semibold text-[#2481cc]"
    } else {
        "h-10 flex-1 rounded-none bg-transparent px-1 text-xs font-medium text-[#748391]"
    }).child(label).on_press(action).build()
}

fn message(
    initials: &str,
    author: &str,
    body: &str,
    time: &str,
    quote: Option<&str>,
    color: &str,
) -> Node {
    let mut bubble = vec![
        text(author)
            .app_class("text-xs font-semibold text-[#14618d]")
            .build(),
    ];
    if let Some(quote) = quote {
        bubble.push(
            text(quote)
                .app_class(
                    "rounded border-l-2 border-[#299ac9] bg-[#e6f3fa] p-2 text-xs text-[#285471]",
                )
                .build(),
        );
    }
    bubble.push(text(body).app_class("text-sm text-slate-800").build());
    bubble.push(text(time).app_class("text-[10px] text-slate-500").build());
    view()
        .app_class("flex-row items-start gap-2")
        .child(avatar(initials, color))
        .child(
            view()
                .app_class("min-w-0 max-w-[84%] gap-1 rounded-xl border border-slate-200 bg-white px-3 py-2")
                .children(bubble),
        )
        .build()
}

fn request_panel(state: &State) -> Node {
    let tabs: Vec<_> = ["Profile", "Requests", "Tickets", "Media", "AI"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| tab(name, &format!("tab:{i}"), state.tab == i))
        .collect();
    let title = ["Hồ sơ", "Yêu cầu", "Ticket", "Media", "AI"][state.tab.min(4)];
    let cards = if state.tab == 1 && state.chat == 0 {
        REQUESTS
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                let incident = matches!(i, 1 | 2);
                (!state.incidents || incident) && (!state.service_only || !incident)
            })
            .map(|(i, (id, title, score, body))| {
                let mut body_nodes = vec![
                    view()
                        .app_class("flex-row flex-wrap items-center gap-1")
                        .child(badge(if i == 1 || i == 2 { "Sự cố" } else { "Yêu cầu DV" }, i == 1 || i == 2))
                        .child(badge(&format!("AI {score}"), false))
                        .child(badge("Chưa tạo ticket · Chưa xử lý", false))
                        .child(badge("Zalo", false))
                        .build(),
                    text(format!("#{id} {title}")).app_class("text-sm font-semibold text-[#166286]").build(),
                    text(*body).app_class("text-xs text-slate-600").build(),
                    text("Lý do: Cần nhóm kỹ thuật xác minh và phối hợp xử lý.")
                        .app_class("rounded border-l border-sky-300 bg-[#edf6fa] p-2 text-xs text-slate-600")
                        .build(),
                ];
                if state.expanded == Some(i) {
                    body_nodes.push(text("Kênh: chưa chọn · SLA: chưa xác định · Nguồn: Zalo").app_class("text-xs text-slate-600").build());
                }
                body_nodes.push(view().app_class("flex-row items-center justify-between gap-2")
                    .child(button()
                        .app_class("h-7 bg-transparent px-1 text-xs text-[#17688d] hover:bg-sky-100")
                        .child(if state.expanded == Some(i) { "Thu gọn" } else { "Xem thêm" })
                        .on_press(format!("expand:{i}")))
                    .child(Node::Menu {
                        class: "text-xs".into(),
                        label: format!("Thao tác #{id}"),
                        options: vec![
                            Choice::new(format!("details:{i}"), "Xem chi tiết"),
                            Choice::new(format!("expand:{i}"), if state.expanded == Some(i) { "Thu gọn" } else { "Xem thêm trong thẻ" }),
                        ],
                    })
                    .build());
                view().app_class("gap-2 rounded-xl border border-slate-200 bg-white p-3").children(body_nodes).build()
            })
            .collect()
    } else {
        vec![
            view()
                .app_class("gap-2 rounded-xl border border-slate-200 bg-white p-3")
                .child(text(title).app_class("text-sm font-semibold text-slate-800"))
                .child(
                    text("Chưa có dữ liệu cho hội thoại này.").app_class("text-xs text-slate-500"),
                )
                .build(),
        ]
    };
    view()
        .app_class(if state.mobile == 2 {
            "min-h-0 w-full flex-col border-l border-slate-200 bg-[#f6f8fa] lg:w-[33%] lg:shrink-0"
        } else {
            "hidden min-h-0 w-full flex-col border-l border-slate-200 bg-[#f6f8fa] lg:flex lg:flex-col lg:w-[33%] lg:shrink-0"
        })
        .child(
            view()
                .app_class("shrink-0 flex-row items-center justify-between border-b border-slate-200 bg-white px-3 py-2")
                .child(text(if state.tab == 1 { "Yêu cầu  166" } else { title }).app_class("text-sm font-bold text-slate-900"))
                .child(Node::Select {
                    class: "w-32 shrink-0".into(),
                    label: "Lọc yêu cầu".into(),
                    value: if state.incidents { "incidents" } else if state.service_only { "service" } else { "all" }.into(),
                    options: vec![
                        Choice::new("all", "Tất cả"),
                        Choice::new("incidents", "Sự cố"),
                        Choice::new("service", "Yêu cầu DV"),
                    ],
                    action: "request-filter".into(),
                }),
        )
        .child(scroll().app_class("min-h-0 flex-1 gap-2 p-2").children(cards))
        .child(view().app_class("shrink-0 flex-row gap-1 border-t border-slate-200 bg-white p-1").children(tabs))
        .build()
}

fn avatar(initials: &str, color: &str) -> Node {
    let class = format!(
        "h-9 w-9 shrink-0 rounded-full bg-[{color}] pt-2 text-center text-sm font-bold text-white"
    );
    text(initials).app_class(&class).build()
}

fn badge(label: &str, warning: bool) -> Node {
    text(label)
        .app_class(if warning {
            "rounded border border-amber-200 bg-amber-50 px-1 py-0.5 text-[10px] text-amber-800"
        } else {
            "rounded border border-[#c7e2ee] bg-[#eef8fc] px-1 py-0.5 text-[10px] text-[#226682]"
        })
        .build()
}

fn tab(label: &str, action: &str, active: bool) -> Node {
    button()
        .app_class(if active {
            "h-7 flex-1 rounded-md bg-[#d9edf8] px-1 text-xs font-semibold text-[#145a8f]"
        } else {
            "h-7 flex-1 rounded-md bg-transparent px-1 text-xs text-slate-600 hover:bg-slate-100"
        })
        .child(label)
        .on_press(action)
        .build()
}
