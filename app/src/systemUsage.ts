import { t } from "./i18n";

export const SYSTEM_USAGE_EVENT = "system-usage";

/** Rust の system_usage::SystemUsage と同じ形。 */
export interface SystemUsage {
  /** 全コアを合わせて 100 とする使用率（%）。 */
  cpu: number;
  memory_used: number;
  memory_total: number;
  /** macOS ではメモリプレッシャー、Windows では使用率から Rust が決める。 */
  memory_high: boolean;
}

// 2 秒ごとに届くので、グラフの幅は約 1 分になる。
const HISTORY = 30;
// 測るのを止めていた間を挟むと、離れた時刻の値が隣り合って見えるので、これより空いたら描き直す。
const GAP_MS = 10_000;
const CPU_HIGH = 90;

interface Cell {
  root: HTMLElement;
  label: HTMLElement;
  line: SVGPathElement;
  area: SVGPathElement;
  value: HTMLElement;
}

/**
 * CPU とメモリの使用率の欄。値は 2 秒ごとに届くので、パネルの行とは別に、作った要素の値だけを書き換える。
 */
export class SystemUsageRow {
  private readonly cpu = cell();
  private readonly memory = cell();
  private history: { cpu: number; memory: number }[] = [];
  private latest: SystemUsage | null = null;
  private latestAt = 0;

  constructor(private readonly container: HTMLElement) {
    container.append(this.cpu.root, this.memory.root);
  }

  push(usage: SystemUsage, now: number): void {
    if (now - this.latestAt > GAP_MS) this.history = [];
    this.latest = usage;
    this.latestAt = now;
    this.history.push({ cpu: usage.cpu, memory: (usage.memory_used / usage.memory_total) * 100 });
    if (this.history.length > HISTORY) this.history.shift();
    this.draw();
  }

  /** 最初の値が届くまでも欄の高さを取り、届いたときにパネルの行が動かないようにする。 */
  show(visible: boolean): void {
    this.container.hidden = !visible;
    if (visible) this.draw();
  }

  private draw(): void {
    const usage = this.latest;
    this.cpu.label.textContent = "CPU";
    this.memory.label.textContent = t("メモリ", "Memory");
    drawCell(
      this.cpu,
      this.history.map((h) => h.cpu),
      usage !== null && usage.cpu >= CPU_HIGH,
    );
    drawCell(
      this.memory,
      this.history.map((h) => h.memory),
      usage !== null && usage.memory_high,
    );
    if (usage) this.memory.root.dataset.tip = memoryTooltip(usage);
  }
}

function memoryTooltip(usage: SystemUsage): string {
  const amount = `${gigabytes(usage.memory_used)} / ${gigabytes(usage.memory_total)} GB`;
  const lines = [t(`メモリ ${amount}`, `Memory ${amount}`)];
  if (usage.memory_high) lines.push(t("空きが少なくなっています", "Running low on memory"));
  return lines.join("\n");
}

// OS の表示と揃え、1024 の 3 乗を 1 GB とする。
function gigabytes(bytes: number): string {
  return (bytes / 1024 ** 3).toFixed(1).replace(/\.0$/, "");
}

function drawCell(target: Cell, values: number[], high: boolean): void {
  const last = values.at(-1);
  target.value.textContent = last === undefined ? "–" : `${Math.round(last)}%`;
  target.root.classList.toggle("high", high);
  // 新しい値を右端に置き、溜まるまでは左を空ける。
  const start = HISTORY - values.length;
  const points = values.map((v, i) => `${start + i} ${(100 - Math.max(0, Math.min(100, v))).toFixed(1)}`);
  const line = points.length > 0 ? `M${points.join("L")}` : "";
  target.line.setAttribute("d", line);
  target.area.setAttribute("d", line && `${line}L${HISTORY - 1} 100L${start} 100Z`);
}

function cell(): Cell {
  const span = (className: string) => {
    const node = document.createElement("span");
    node.className = className;
    return node;
  };
  const path = (className: string) => {
    const node = document.createElementNS("http://www.w3.org/2000/svg", "path");
    node.setAttribute("class", className);
    return node;
  };
  const root = span("system-cell");
  const label = span("system-label");
  const value = span("system-value");
  const graph = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  graph.setAttribute("class", "system-graph");
  graph.setAttribute("viewBox", `0 0 ${HISTORY - 1} 100`);
  graph.setAttribute("preserveAspectRatio", "none");
  graph.setAttribute("aria-hidden", "true");
  const area = path("system-area");
  const line = path("system-line");
  graph.append(area, line);
  root.append(label, graph, value);
  return { root, label, line, area, value };
}
