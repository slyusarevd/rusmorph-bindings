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
