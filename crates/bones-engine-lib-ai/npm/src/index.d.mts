export type {
  Action,
  Change,
  ChangedOutcome,
  Description,
  Finding,
  FindingKind,
  FoundSection,
  InspectOptions,
  InstallOptions,
  InstalledOutcome,
  InstalledServer,
  InstalledSkill,
  Lifetime,
  Method,
  PluginDescription,
  Request,
  Response,
  Section,
  SetupConfig,
  State,
  Target,
  Tool,
  ToolDescription,
  UninstallOptions,
} from "./wasm/interfaces/bones-lib-ai-api.d.ts";

export type {
  DirEntry,
  EntryKind,
  HostError,
  HostErrorKind,
  PathStyle,
} from "./wasm/interfaces/bones-lib-ai-host.d.ts";

type GeneratedApi = typeof import("./wasm/interfaces/bones-lib-ai-api.d.ts");
type GeneratedHost = typeof import("./wasm/interfaces/bones-lib-ai-host.d.ts");

export type Host = {
  [K in keyof GeneratedHost]: GeneratedHost[K];
};

export interface NodeHostOptions {
  allowLinks?: boolean;
  homeDir?: string | null;
}

export interface CreateLibAiOptions extends NodeHostOptions {
  host?: Host;
}

export type LibAi = {
  [K in keyof GeneratedApi]: GeneratedApi[K];
};

export declare function createNodeHost(options?: NodeHostOptions): Host;
export declare function createLibAi(options?: CreateLibAiOptions): Promise<LibAi>;
