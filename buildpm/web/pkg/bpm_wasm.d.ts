/* tslint:disable */
/* eslint-disable */
/**
 * The tool catalog as JSON (for the op console and agent docs).
 */
export function tools_json(): string;
export class Engine {
  free(): void;
  project_json(): string;
  /**
   * Create from a template ("empty" | "basement"); `today` is YYYY-MM-DD.
   */
  constructor(id: string, name: string, template: string, today: string);
  rev(): number;
  /**
   * Run any tool (op or query). Returns a JSON ToolOutput. `at` is an ISO timestamp (its date becomes "today").
   */
  call(name: string, args_json: string, actor: string, at: string): string;
  redo(): boolean;
  undo(): boolean;
  can_redo(): boolean;
  can_undo(): boolean;
  static from_json(json: string): Engine;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly __wbg_engine_free: (a: number, b: number) => void;
  readonly engine_call: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => [number, number];
  readonly engine_can_redo: (a: number) => number;
  readonly engine_can_undo: (a: number) => number;
  readonly engine_from_json: (a: number, b: number) => [number, number, number];
  readonly engine_new: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => [number, number, number];
  readonly engine_project_json: (a: number) => [number, number];
  readonly engine_redo: (a: number) => number;
  readonly engine_rev: (a: number) => number;
  readonly engine_undo: (a: number) => number;
  readonly tools_json: () => [number, number];
  readonly __wbindgen_export_0: WebAssembly.Table;
  readonly __wbindgen_free: (a: number, b: number, c: number) => void;
  readonly __wbindgen_malloc: (a: number, b: number) => number;
  readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
  readonly __externref_table_dealloc: (a: number) => void;
  readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;
/**
* Instantiates the given `module`, which can either be bytes or
* a precompiled `WebAssembly.Module`.
*
* @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
*
* @returns {InitOutput}
*/
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
* If `module_or_path` is {RequestInfo} or {URL}, makes a request and
* for everything else, calls `WebAssembly.instantiate` directly.
*
* @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
*
* @returns {Promise<InitOutput>}
*/
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
