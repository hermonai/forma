// One design session on a headless FORMA: every engine command, typed by the bindings
// `cargo xtask typescript` generates from `forma commands --schemas`.
import { resolve } from "node:path";
import { locateCli } from "./cli.ts";
import { McpClient } from "./mcp.ts";
import type { CommandId, CommandParams } from "./generated/commands.ts";

export type RequirementMetric = "area_mm2" | "body_count" | "mass_g" | "size_x_mm" | "size_y_mm" | "size_z_mm" | "volume_mm3";
export type EngineeringBrief = Partial<Record<RequirementMetric, { min: number; max?: number } | { min?: number; max: number }>>;

export interface RequirementReport {
  schema: "forma.requirements/1";
  document_id: string;
  revision: number;
  status: "pass" | "fail" | "review";
  blockers: string[];
  warning_count: number;
  checks: {
    metric: RequirementMetric;
    min: number | null;
    max: number | null;
    observed: number | null;
    margin: number | null;
    status: "pass" | "fail" | "unknown";
  }[];
  next: string;
}

export interface SessionOptions {
  /** A design (.sc) or script to start from. */
  design?: string;
  /** Folders the session may read and write besides the working directory. */
  allowPaths?: string[];
  /** The FORMA CLI to run (default: found as `locateCli` finds it). */
  cli?: string;
}

export class Session {
  /** Every command sent, in order, as a replay script's steps. */
  readonly log: { command: string; params: unknown }[] = [];

  private constructor(private client: McpClient) {}

  static async open(opts: SessionOptions = {}): Promise<Session> {
    const cli = opts.cli ?? (await locateCli()).path;
    const args = ["--headless"];
    if (opts.design) args.push("--in", resolve(opts.design));
    for (const p of [process.cwd(), ...(opts.allowPaths ?? [])]) args.push("--allow-path", resolve(p));
    return new Session(await McpClient.start(cli, args));
  }

  get serverVersion(): string {
    return this.client.serverVersion;
  }

  /** Runs an engine command by its id and returns its result. */
  async run<C extends CommandId>(command: C, params: CommandParams[C]): Promise<any> {
    const clean = JSON.parse(JSON.stringify(params ?? {}));
    this.log.push({ command, params: clean });
    return this.client.callTool("execute", { command, params: clean });
  }

  /** Read the model once per evaluation. Failed limits return evidence, malformed briefs throw. */
  checkRequirements(requirements: EngineeringBrief): Promise<RequirementReport> {
    return this.tool("check_requirements", { requirements });
  }

  /** Calls an MCP tool by name (`measure`, `inspect_design`, ...). */
  tool(name: string, args: object = {}): Promise<any> {
    return this.client.callTool(name, args);
  }

  close(): Promise<void> {
    return this.client.close();
  }
}
