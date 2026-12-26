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
  disk: DiskRate | null;
}

/** 1 秒あたりのバイト数。 */
interface DiskRate {
  read: number;
  written: number;
}

// 2 秒ごとに届くので、グラフの幅は約 1 分になる。
const HISTORY = 30;
// 測るのを止めていた間を挟むと、離れた時刻の値が隣り合って見えるので、これより空いたら描き直す。
const GAP_MS = 10_000;
const CPU_HIGH = 90;
// ディスクの速さには 100% にあたる値が無いので、グラフの上端は直近の最大値に合わせる。ただし、小さな読み書きが
// 大きな山に見えないよう、これより下げない。
const DISK_MIN_SCALE = 50e6;

interface Cell {
  root: HTMLElement;
  label: HTMLElement;
  areas: SVGPathElement[];
  line: SVGPathElement;
  value: HTMLElement;
}

/**
 * CPU とメモリの使用率とディスクの速さの欄。値は 2 秒ごとに届くので、パネルの行とは別に、作った要素の値だけを書き換える。
 */
export class SystemUsageRow {
  private readonly cpu = cell("system-cpu", "system-area");
  private readonly memory = cell("system-memory", "system-area");
  private readonly disk = cell("system-disk", "system-area", "system-area-read");
  private history: { cpu: number; memory: number; disk: DiskRate }[] = [];
  private latest: SystemUsage | null = null;
  private latestAt = 0;

  constructor(private readonly container: HTMLElement) {
    container.append(this.cpu.root, this.memory.root, this.disk.root);
  }

  push(usage: SystemUsage, now: number): void {
    if (now - this.latestAt > GAP_MS) this.history = [];
    this.latest = usage;
    this.latestAt = now;
    this.history.push({
      cpu: usage.cpu,
      memory: (usage.memory_used / usage.memory_total) * 100,
      disk: usage.disk ?? { read: 0, written: 0 },
    });
    if (this.history.length > HISTORY) this.history.shift();
    if (!this.container.hidden) this.draw();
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
    this.disk.label.textContent = t("ディスク", "Disk");
    const cpu = this.history.map((h) => h.cpu);
    const memory = this.history.map((h) => h.memory);
    drawCell(this.cpu, [cpu], percent(cpu.at(-1)), usage !== null && usage.cpu >= CPU_HIGH);
    drawCell(this.memory, [memory], percent(memory.at(-1)), usage !== null && usage.memory_high);
    const disk = usage?.disk ?? null;
    const top = Math.max(DISK_MIN_SCALE, ...this.history.map((h) => h.disk.read + h.disk.written));
    drawCell(
      this.disk,
      [
        this.history.map((h) => (h.disk.written / top) * 100),
        this.history.map((h) => ((h.disk.read + h.disk.written) / top) * 100),
      ],
      disk && speed(disk.read + disk.written),
      false,
    );
    if (usage) this.memory.root.dataset.tip = memoryTooltip(usage);
    if (disk) this.disk.root.dataset.tip = diskTooltip(disk);
  }
}

function percent(value: number | undefined): string | null {
  return value === undefined ? null : `${Math.round(value)}%`;
}

function diskTooltip(disk: DiskRate): string {
  const read = speed(disk.read);
  const written = speed(disk.written);
  return [t(`書き込み ${written}`, `Write ${written}`), t(`読み取り ${read}`, `Read ${read}`)].join("\n");
}

// ディスクの容量の表記と揃え、1000 の 2 乗を 1 MB とする。
function speed(bytes: number): string {
  const mb = bytes / 1e6;
  if (mb >= 999.5) return `${(mb / 1000).toFixed(1)} GB/s`;
  return `${mb.toFixed(mb < 9.95 ? 1 : 0)} MB/s`;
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

function drawCell(target: Cell, layers: number[][], value: string | null, high: boolean): void {
  target.value.textContent = value ?? "–";
  target.root.classList.toggle("high", high);
  let base: number[] | null = null;
  target.areas.forEach((area, i) => {
    const top = layers[i] ?? [];
    area.setAttribute("d", areaPath(top, base));
    base = top;
  });
  target.line.setAttribute("d", base ? linePath(base) : "");
}

/** 新しい値を右端に置き、溜まるまでは左を空ける。 */
function points(values: number[]): string[] {
  const start = HISTORY - values.length;
  return values.map((v, i) => `${start + i} ${(100 - Math.max(0, Math.min(100, v))).toFixed(1)}`);
}

function linePath(values: number[]): string {
  return values.length === 0 ? "" : `M${points(values).join("L")}`;
}

/** top と base の間を塗る。base が無ければ下端まで塗る。 */
function areaPath(top: number[], base: number[] | null): string {
  if (top.length === 0) return "";
  const bottom = base ? points(base).reverse() : [`${HISTORY - 1} 100`, `${HISTORY - top.length} 100`];
  return `M${[...points(top), ...bottom].join("L")}Z`;
}

/** areas は下から順に塗る面のクラス名。輪郭線はいちばん上の面の上端に引く。 */
function cell(kind: string, ...areas: string[]): Cell {
  const span = (className: string) => {
    const node = document.createElement("span");
    node.className = className;
    return node;
  };
  const root = span(`system-cell ${kind}`);
  const label = span("system-label");
  const value = span("system-value");
  const graph = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  graph.setAttribute("class", "system-graph");
  graph.setAttribute("viewBox", `0 0 ${HISTORY - 1} 100`);
  graph.setAttribute("preserveAspectRatio", "none");
  graph.setAttribute("aria-hidden", "true");
  const path = (className: string) => {
    const node = document.createElementNS("http://www.w3.org/2000/svg", "path");
    node.setAttribute("class", className);
    return node;
  };
  const paths = areas.map(path);
  const line = path("system-line");
  graph.append(...paths, line);
  root.append(graph, label, value);
  return { root, label, areas: paths, line, value };
}
