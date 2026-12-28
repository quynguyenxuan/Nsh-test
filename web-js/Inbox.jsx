import { computed, Scroll, signal, Text, View } from "nsh";
import {
  Button, Input, Select, DropdownMenu, DropdownMenuItem,
  Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "nsh-ui";
import { chats, requests, thread } from "./data.js";

const labels = {
  inbox: "H\u1ed9i tho\u1ea1i", messages: "Tin nh\u1eafn", requests: "Y\u00eau c\u1ea7u", all: "T\u1ea5t c\u1ea3",
  personal: "C\u00e1 nh\u00e2n", group: "Nh\u00f3m", priority: "\u01afu ti\u00ean", incident: "S\u1ef1 c\u1ed1",
  service: "Y\u00eau c\u1ea7u DV", actions: "Thao t\u00e1c", details: "Xem chi ti\u1ebft", close: "\u0110\u00f3ng",
  more: "Xem th\u00eam", moreInCard: "Xem th\u00eam trong th\u1ebb", less: "Thu g\u1ecdn",
};
const selected = signal(0);
const query = signal("");
const chatFilter = signal("all");
const requestFilter = signal("all");
const mobilePane = signal("inbox");
const activeTab = signal("Requests");
const expanded = signal(null);
const detail = signal(null);
const requestOptions = [
  { value: "all", title: labels.all },
  { value: "incident", title: labels.incident },
  { value: "service", title: labels.service },
];
const visibleChats = computed(() => chats.map((chat, index) => ({ chat, index })).filter(({ chat }) => {
  const category = chatFilter();
  const needle = query().trim().toLowerCase();
  const allowed = category === "all" || category === "priority" && chat.priority ||
    category === "personal" && !chat.group || category === "group" && chat.group;
  return allowed && (chat.name.toLowerCase().includes(needle) || chat.preview.toLowerCase().includes(needle));
}));
const visibleRequests = computed(() => selected() !== 0 || activeTab() !== "Requests" ? [] : requests.filter(
  (request) => requestFilter() === "all" || request.incident === (requestFilter() === "incident"),
));

function Avatar(props) {
  return <View class={`h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[${props.color || "#70b995"}]`}>
    <Text class="text-sm font-bold text-white">{props.initials}</Text>
  </View>;
}

function Tag({ children, warm = false }) {
  return <Text class={warm ? "rounded border border-amber-200 bg-amber-50 px-1 text-[10px] text-amber-800" : "rounded border border-[#c7e2ee] bg-[#eef8fc] px-1 text-[10px] text-[#226682]"}>{children}</Text>;
}

function Tab(props) {
  return <Button size="xs" variant="ghost" class={props.active ? "flex-1 bg-[#d9edf8] text-[#145a8f]" : "flex-1 text-slate-600"} onPress={props.choose}>{props.label}</Button>;
}

function ChatList() {
  return (
    <View class={`${mobilePane() === "inbox" ? "" : "hidden lg:flex lg:flex-col"} min-h-0 w-full shrink-0 border-r border-slate-200 bg-white lg:w-1/4 xl:w-[21%]`}>
      <View class="shrink-0 gap-2 border-b border-slate-200 bg-[#f6f8fa] px-2 py-2">
        <Input size="sm" value={query()} onChange={({ value }) => query.set(value)} accessibilityLabel={"T\u00ecm h\u1ed9i tho\u1ea1i"} placeholder={"T\u00ecm theo t\u00ean, n\u1ed9i dung tin nh\u1eafn"} />
        <View class="flex-row justify-between px-1">
          <Text class="text-[11px] text-slate-500">{"Ch\u01b0a \u0111\u1ecdc 0"}</Text>
          <Text class="text-[11px] text-slate-500">{"Ch\u01b0a rep 0"}</Text>
        </View>
        <View class="flex-row gap-1 rounded-lg bg-[#eaf0f4] p-1">
          {["all", "personal", "group", "priority"].map((filter) => (
            <Tab key={filter} label={labels[filter]} active={chatFilter() === filter} choose={() => chatFilter.set(filter)} />
          ))}
        </View>
        <Text class="px-1 text-[11px] text-slate-500">{`${visibleChats().length} h\u1ed9i tho\u1ea1i`}</Text>
      </View>
      <Scroll class="min-h-0 flex-1">
        {visibleChats().map(({ chat, index }) => (
          <View key={chat.name} class={selected() === index ? "flex-row items-center gap-2 border-b border-sky-100 bg-[#dceef7] p-2" : "flex-row items-center gap-2 border-b border-slate-100 p-2"}>
            <Avatar initials={chat.initials} />
            <View class="min-w-0 flex-1">
              <View class="flex-row items-center justify-between gap-1">
                <Button size="xs" variant="ghost" class="min-w-0 flex-1 justify-start px-1 text-[#164a63]" onPress={() => {
                  selected.set(index);
                  mobilePane.set("messages");
                  expanded.set(null);
                }}>{chat.name}</Button>
                <Text class="text-[10px] text-slate-500">{chat.date}</Text>
              </View>
              <Text class="text-xs text-slate-600">{chat.preview}</Text>
              <View class="mt-1 flex-row flex-wrap gap-1">
                <Tag warm>{chat.priority ? "VIP" : "Normal"}</Tag>
                <Tag>{`${chat.requests} Request m\u1edf`}</Tag>
              </View>
            </View>
          </View>
        ))}
      </Scroll>
    </View>
  );
}

function Message({ item }) {
  return <View class="flex-row items-start gap-2">
    <Avatar initials={item.initials} color={item.color} />
    <View class="min-w-0 max-w-[84%] gap-1 rounded-xl border border-slate-200 bg-white px-3 py-2">
      <Text class="text-xs font-semibold text-[#14618d]">{item.author}</Text>
      {item.quote ? <Text class="rounded border-l-2 border-[#299ac9] bg-[#e6f3fa] p-2 text-xs text-[#285471]">{item.quote}</Text> : null}
      <Text class="text-sm text-slate-800">{item.body}</Text>
      <Text class="text-[10px] text-slate-500">{item.time}</Text>
    </View>
  </View>;
}

function Conversation() {
  const chat = computed(() => chats[selected()]);
  const messages = computed(() => selected() === 0 ? thread : [{
    initials: chat().initials, author: chat().name, body: chat().preview, time: chat().date, color: "#70b995",
  }]);
  return <View class={`${mobilePane() === "messages" ? "" : "hidden lg:flex lg:flex-col"} min-h-0 min-w-0 flex-1 bg-[#eef2f5]`}>
    <View class="shrink-0 flex-row items-center gap-3 border-b border-slate-200 bg-white px-4 py-3">
      <Avatar initials={chat().initials} />
      <View class="flex-1 gap-1">
        <View class="flex-row flex-wrap items-center gap-2">
          <Text class="text-base font-semibold text-slate-900">{chat().name}</Text>
          <Tag>{chat().group ? labels.group : labels.personal}</Tag>
          <Tag>{"Ch\u01b0a ph\u00e2n lo\u1ea1i"}</Tag>
        </View>
        <Text class="text-xs text-slate-500">{"G\u1eedi b\u1eb1ng: NetNam H\u00e0 N\u1ed9i"}</Text>
      </View>
    </View>
    <View class="shrink-0 border-b border-slate-200 bg-[#f7f8f9] px-4 py-2">
      <Text class="text-xs font-semibold text-slate-700">{"Nick \u0111\u00e3 b\u1ecb x\u00f3a \u2014 ch\u1ec9 xem l\u1ea1i l\u1ecbch s\u1eed"}</Text>
    </View>
    <Scroll class="min-h-0 flex-1 gap-5 bg-linear-to-b from-[#edf1f4] to-[#e4ecf0] p-4">
      {messages().map((item) => <Message key={`${item.author}-${item.time}`} item={item} />)}
    </Scroll>
    <View class="shrink-0 items-center border-t border-slate-200 bg-white p-3">
      <Text class="rounded-full border border-orange-200 bg-orange-50 px-3 py-2 text-xs font-semibold text-amber-800">{"Ri\u00eang t\u01b0 \u2014 ch\u1ec9 ch\u00ednh ch\u1ee7 nick g\u1eedi \u0111\u01b0\u1ee3c tin"}</Text>
    </View>
  </View>;
}

function RequestCard({ request }) {
  const toggle = () => expanded.set(expanded() === request.id ? null : request.id);
  return <View class="gap-2 rounded-xl border border-slate-200 bg-white p-3">
    <View class="flex-row flex-wrap items-center gap-1">
      <Tag warm={request.incident}>{request.incident ? labels.incident : labels.service}</Tag>
      <Tag>{`AI ${request.score}`}</Tag>
      <Tag>{"Ch\u01b0a t\u1ea1o ticket"}</Tag>
      <Tag>Zalo</Tag>
    </View>
    <Text class="text-sm font-semibold text-[#166286]">{`#${request.id} ${request.title}`}</Text>
    <Text class="text-xs text-slate-600">{request.description}</Text>
    <Text class="rounded border-l border-sky-300 bg-[#edf6fa] p-2 text-xs text-slate-600">{"L\u00fd do: C\u1ea7n nh\u00f3m k\u1ef9 thu\u1eadt x\u00e1c minh v\u00e0 ph\u1ed1i h\u1ee3p x\u1eed l\u00fd."}</Text>
    {expanded() === request.id ? <Text class="text-xs text-slate-600">{"K\u00eanh: ch\u01b0a ch\u1ecdn \u00b7 SLA: ch\u01b0a x\u00e1c \u0111\u1ecbnh"}</Text> : null}
    <View class="flex-row items-center justify-between gap-2">
      <Button size="xs" variant="ghost" onPress={toggle}>{expanded() === request.id ? labels.less : labels.more}</Button>
      <DropdownMenu trigger={<Button size="sm" variant="outline">{`${labels.actions} #${request.id}`}</Button>}>
        <DropdownMenuItem onSelect={() => detail.set(request)}>{labels.details}</DropdownMenuItem>
        <DropdownMenuItem onSelect={toggle}>{expanded() === request.id ? labels.less : labels.moreInCard}</DropdownMenuItem>
      </DropdownMenu>
    </View>
  </View>;
}

function Requests() {
  return <View class={`${mobilePane() === "requests" ? "" : "hidden lg:flex lg:flex-col"} min-h-0 w-full shrink-0 border-l border-slate-200 bg-[#f6f8fa] lg:w-[33%]`}>
    <View class="shrink-0 flex-row items-center justify-between gap-2 border-b border-slate-200 bg-white px-3 py-2">
      <Text class="text-sm font-bold text-slate-900">{activeTab() === "Requests" ? `${labels.requests}  166` : activeTab()}</Text>
      <Select class="w-32" size="sm" items={requestOptions} value={requestFilter()} onChange={({ value }) => requestFilter.set(value || "all")} accessibilityLabel={"L\u1ecdc y\u00eau c\u1ea7u"} />
    </View>
    <Scroll class="min-h-0 flex-1 gap-2 p-2">
      {visibleRequests().length > 0 ? visibleRequests().map((request) => <RequestCard key={request.id} request={request} />) :
        <Text class="rounded-lg border border-slate-200 bg-white p-3 text-xs text-slate-500">{"Ch\u01b0a c\u00f3 d\u1eef li\u1ec7u cho h\u1ed9i tho\u1ea1i n\u00e0y."}</Text>}
    </Scroll>
    <View class="shrink-0 flex-row gap-1 border-t border-slate-200 bg-white p-1">
      {["Profile", "Requests", "Tickets", "Media", "AI"].map((tab) => <Tab key={tab} label={tab} active={activeTab() === tab} choose={() => activeTab.set(tab)} />)}
    </View>
  </View>;
}

export function Inbox() {
  return <View class="min-h-0 flex-1">
    <View class="shrink-0 flex-row gap-1 border-b border-slate-200 bg-white p-1 lg:hidden">
      {["inbox", "messages", "requests"].map((pane) => <Tab key={pane} label={labels[pane]} active={mobilePane() === pane} choose={() => mobilePane.set(pane)} />)}
    </View>
    <View class="min-h-0 flex-1 flex-row"><ChatList /><Conversation /><Requests /></View>
    <Dialog open={detail() !== null} onOpenChange={({ open }) => { if (!open) detail.set(null); }}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{detail() ? `#${detail().id} ${detail().title}` : labels.details}</DialogTitle>
          <DialogDescription>{detail()?.description || ""}</DialogDescription>
        </DialogHeader>
        <Text>{detail() ? `AI: ${detail().score}` : ""}</Text>
        <DialogFooter><DialogClose>{labels.close}</DialogClose></DialogFooter>
      </DialogContent>
    </Dialog>
  </View>;
}
