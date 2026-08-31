export type ToolName =
  | "ping"
  | "traceroute"
  | "mtr"
  | "dns"
  | "whois"
  | "portscan"
  | "arp";

export type PanelStatus = "running" | "done" | "error";

export interface Panel {
  id: string;
  tool: ToolName;
  target: string;
  params: Record<string, unknown>;
  status: PanelStatus;
  createdAt: number;
}
