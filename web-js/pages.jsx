import { Scroll, signal, Text, View } from "nsh";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Input, Progress, Switch } from "nsh-ui";
import { navigation, requests } from "./data.js";

const alertsEnabled = signal(true);
const counters = [["H\u1ed9i tho\u1ea1i", 11], ["Y\u00eau c\u1ea7u m\u1edf", 166], ["S\u1ef1 c\u1ed1", 3]];
const lists = {
  complaints: [["PN-120", "K\u1ebft n\u1ed1i thi\u1ebfu \u1ed5n \u0111\u1ecbnh"], ["PN-118", "Ph\u1ea3n h\u1ed3i ch\u1eadm"]],
  shifts: [["CA-01", "Ca s\u00e1ng \u00b7 06:00\u201314:00"], ["CA-02", "Ca chi\u1ec1u \u00b7 14:00\u201322:00"], ["CA-03", "Ca \u0111\u00eam \u00b7 22:00\u201306:00"]],
  tickets: [["TK-1682", "X\u00e1c minh tuy\u1ebfn VAP"], ["TK-1678", "Chu\u1ea9n b\u1ecb c\u00e1p v\u00e0 thi\u1ebft b\u1ecb cho NCC"]],
};

function Panel(props) {
  return <Card class="min-w-0 flex-1">
    <CardHeader><CardTitle>{props.title}</CardTitle>{props.description ? <CardDescription>{props.description}</CardDescription> : null}</CardHeader>
    {props.children === undefined ? null : <CardContent>{props.children}</CardContent>}
  </Card>;
}

function Screen(props) {
  return <Scroll class="min-h-0 flex-1 bg-[#edf4f8] p-4 md:p-6">
    <View class="gap-4">
      <Text class="text-2xl font-bold text-[#102f3e]">{props.title}</Text>
      {props.children}
    </View>
  </Scroll>;
}

export function Page(props) {
  const title = () => (navigation.find(([key]) => key === props.id)?.[1] || "NetCare AI").replace(/^\S+\s+/, "");
  return <Screen title={title()}>
    {props.id === "dashboard" ? (
      <View class="flex-row flex-wrap gap-3">
        {counters.map(([label, count]) => <Panel key={label} title={label}>
          <Text class="text-3xl font-bold text-[#155577]">{count}</Text>
        </Panel>)}
      </View>
    ) : props.id === "settings" ? (
      <Panel title={"Th\u00f4ng b\u00e1o"} description={"T\u00f9y ch\u1ecdn trong phi\u00ean hi\u1ec7n t\u1ea1i"}>
        <Switch checked={alertsEnabled()} onChange={({ checked }) => alertsEnabled.set(checked)} accessibilityLabel={"Th\u00f4ng b\u00e1o"} />
      </Panel>
    ) : props.id === "requests" ? requests.map((request) => (
      <Panel key={request.id} title={`#${request.id} ${request.title}`} description={request.description} />
    )) : (lists[props.id] || []).map(([ref, description]) => <Panel key={ref} title={ref} description={description} />)}
  </Screen>;
}

export function DemoUI() {
  const count = signal(0);
  const enabled = signal(false);
  return <Screen title="Demo UI">
    <Panel title="JavaScript controls" description="A small NSH UI playground for testing hot reload.">
      <View class="gap-3">
        <View class="flex-row items-center gap-3">
          <Button onPress={() => count.set(count() + 1)}>Run</Button>
          <Badge>{`Runs: ${count()}`}</Badge>
          <Button variant="outline" onPress={() => count.set(0)}>Reset</Button>
        </View>
        <Progress value={Math.min(count() * 10, 100)} accessibilityLabel="Demo progress" />
        <Input placeholder="Try typing here" accessibilityLabel="Example input" />
        <Switch checked={enabled()} onChange={({ checked }) => enabled.set(checked)} accessibilityLabel="Example switch" />
      </View>
    </Panel>
  </Screen>;
}
