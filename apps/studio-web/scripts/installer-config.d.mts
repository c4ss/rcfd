// Types of installer-config.mjs for tests/unit/installers.spec.ts (the scripts are plain JavaScript).
export declare const PRODUCT_NAME: string;
export declare const APP_ID: string;
export declare const EXECUTABLE: string;
export declare const DESKTOP_NAME: string;
export declare const WINDOWS_INSTALL_FOLDER: string;
export declare const INSTALLER_METADATA: { description: string; author: { name: string; url: string }; homepage: string; desktopName: string };
export declare function runtimePackage(pkg: Record<string, unknown>): Record<string, unknown>;
export declare function builderConfig(o: {
  pkg: { devDependencies: Record<string, string> } & Record<string, unknown>;
  stage: string;
  output: string;
  sign: boolean;
}): Record<string, any>;
/** F-1003 (ADR 0868): the programs shipped in <resources>/bin, with the cargo package of each. */
export interface EngineBinary {
  readonly name: 'rcfd-mcp' | 'rcfd' | 'rcfd-runner' | 'rcfd-solid-run';
  readonly pkg: string;
}
export declare const ENGINE_BINARIES: readonly EngineBinary[];
export declare function engineFile(name: string, platform?: NodeJS.Platform): string;
export declare function missingEngineBinaries(dir: string, isFile: (p: string) => boolean, platform?: NodeJS.Platform): EngineBinary[];
export declare function engineBuildCommand(parts?: readonly EngineBinary[]): string;
