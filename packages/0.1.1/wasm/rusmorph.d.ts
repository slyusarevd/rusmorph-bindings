export type CaseName = "nominative" | "genitive" | "dative" | "accusative" | "instrumental" | "prepositional";
export type Gender = "unknown" | "male" | "female";
export interface Reading {
    word: string;
    normalForm: string;
    tag: string;
    score: number;
    isKnown: boolean;
}
export interface WordVariant {
    normalForm: string;
    isKnown: boolean;
    forms: Record<CaseName, string | null>;
}
export interface WordForms {
    singular: WordVariant[];
    plural: WordVariant[];
}
export interface FioNotice {
    kind: string;
    message: string;
    fragment: string;
    alternatives: string[];
}
export interface FioForms {
    gender: Gender;
    parts: { kind: "Surname" | "FirstName" | "Patronymic"; text: string }[];
    forms: Record<CaseName, { value: string; notices: FioNotice[] }>;
}

export class MorphAnalyzer {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    agreeWithNumber(word: string, number: number): (string | null)[];
    inflectFio(text: string, gender?: Gender | null): FioForms;
    inflectWord(word: string): WordForms;
    normalForms(word: string): string[];
    parse(word: string): Reading[];
    suggest(word: string, maxDistance?: number | null, limit?: number | null): string[];
    wordIsKnown(word: string): boolean;
}

export function analyzer(): MorphAnalyzer;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_morphanalyzer_free: (a: number, b: number) => void;
    readonly analyzer: () => [number, number, number];
    readonly morphanalyzer_agreeWithNumber: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly morphanalyzer_inflectFio: (a: number, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly morphanalyzer_inflectWord: (a: number, b: number, c: number) => [number, number, number];
    readonly morphanalyzer_normalForms: (a: number, b: number, c: number) => [number, number, number, number];
    readonly morphanalyzer_parse: (a: number, b: number, c: number) => [number, number, number];
    readonly morphanalyzer_suggest: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number, number, number];
    readonly morphanalyzer_wordIsKnown: (a: number, b: number, c: number) => [number, number, number];
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __externref_drop_slice: (a: number, b: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
