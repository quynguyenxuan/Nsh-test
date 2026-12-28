import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Input } from "nsh-ui";
import { navigation } from "./data.js";
import { Inbox } from "./Inbox.jsx";
import { Page, DemoUI } from "./pages.jsx";

const current = signal("messages");

function goTo(value) {
  const query = value.trim().toLowerCase();
  const match = navigation.find(([id, label]) => query && (id.includes(query) || label.toLowerCase().includes(query)));
  if (match) current.set(match[0]);
}

function App() {
  return (
    <View class="flex-1 bg-[#eef3f6]">
      <View class="shrink-0 gap-2 border-b border-[#2d87a6] bg-[#102f3e] px-3 py-2 lg:flex-row lg:items-center lg:gap-4">
        <View class="flex-row items-center gap-2">
          <Text class="rounded-lg bg-[#226584] px-2 py-1 text-lg font-bold text-[#a7eee9]">{"\u2733"}</Text>
          <Text class="text-sm font-bold text-white">NetCare AI JS</Text>
        </View>
        <View class="min-w-0 flex-1 flex-row flex-wrap items-center gap-1">
          {navigation.map(([id, label]) => (
            <Button key={id} size="sm" variant="ghost"
              class={current() === id ? "border border-[#3699bf] bg-[#194c65] text-white" : "text-[#b5cbd6]"}
              onPress={() => current.set(id)}>{label}</Button>
          ))}
        </View>
        <View class="hidden flex-row items-center gap-3 xl:flex">
          <Input class="w-44 bg-[#224655] text-white" placeholder={"T\u00ecm trang"} accessibilityLabel={"T\u00ecm trang"} onSubmit={({ value }) => goTo(value)} />
          <Text class="rounded-full bg-[#f5a321] px-2 py-1 text-sm font-bold text-white">NA</Text>
        </View>
      </View>
      {current() === "messages" ? <Inbox /> : current() === "demoui" ? <DemoUI /> : <Page id={current()} />}
    </View>
  );
}

mount(() => <Window id="main">{App}</Window>);
