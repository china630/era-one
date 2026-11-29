/**
 * ERA Script EOM v1 — ambient types for migrated TypeScript (ADR-0032 / Phase C–G).
 * Not a VBA runtime. Sandbox host injects `workbook` / `doc` / `ui` / `registerUdf`.
 */

export interface Range {
  getValues(): Promise<unknown>;
  setValues(v: unknown): Promise<void>;
  clear(): Promise<void>;
  offset(rows: number, cols: number): Range;
  readonly column: number;
  readonly row: number;
  readonly address: string;
}

export interface ChangeEvent {
  range: Range;
}

export type SheetEvent = "change" | "selectionChange";
export type WorkbookEvent = "open" | "beforeClose";
export type DocumentEvent = "open" | "close";

export interface Sheet {
  range(a1: string): Range;
  readonly name: string;
  on(event: "change", handler: (e: ChangeEvent) => void | Promise<void>): void;
  on(event: "selectionChange", handler: (e: ChangeEvent) => void | Promise<void>): void;
}

export interface Workbook {
  sheet(nameOrIndex: string | number): Sheet;
  sheetNames(): string[];
  on(event: WorkbookEvent, handler: () => void | Promise<void>): void;
}

/** Word Docs range (Phase G) — not MS Word twin. */
export interface DocRange {
  getText(): Promise<string>;
  setText(t: unknown): Promise<void>;
  insertAfter(t: unknown): Promise<void>;
  clear(): Promise<void>;
}

export interface Doc {
  readonly content: DocRange;
  readonly selection: DocRange;
  range(start: number, end: number): DocRange;
  on(event: DocumentEvent, handler: () => void | Promise<void>): void;
}

export interface ModalControl {
  id: string;
  type: "button" | "textbox" | "label" | "checkbox" | "unknown";
  label?: string;
}

/** FormIR modal schema (Phase F) — not a VBA UserForm runtime. */
export interface ModalSchema {
  name: string;
  kind: "modal";
  title: string;
  controls: ModalControl[];
}

export interface Ui {
  msgBox(text: unknown, opts?: unknown): Promise<void>;
  inputBox(prompt: unknown): Promise<string | null>;
  /** Open FormIR modal by name or inline schema (host resolves). */
  openModal(form: string | ModalSchema): Promise<Record<string, unknown> | null>;
}

/** Register a formula UDF name → pure function (host calc bridge). */
export declare function registerUdf(
  name: string,
  fn: (...args: unknown[]) => unknown
): void;

export declare const workbook: Workbook;
/** Docs host binding (`doc` avoids clashing with DOM `document`). */
export declare const doc: Doc;
export declare const ui: Ui;

declare module "@era/script" {
  export const workbook: Workbook;
  export const doc: Doc;
  export const ui: Ui;
  export function registerUdf(
    name: string,
    fn: (...args: unknown[]) => unknown
  ): void;
  export type Range = import("./era-script").Range;
  export type DocRange = import("./era-script").DocRange;
  export type ChangeEvent = import("./era-script").ChangeEvent;
}
