export const FLOW_CASE: string;
export const SOLID_CASE: string;
export const FLOW: string;
export const SOLID: string;
export function airMesh(): string;
export function wingMesh(): string;
export function runOf(folder: string, name: string): string | null;
export function requests(folder: string): { readonly t: string; readonly says: string; readonly request: string; readonly back: boolean }[];
