// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

/** Tool packages are ESM modules served by the `ext-asset` protocol. */
declare module "http://ext-asset.localhost/*" {
  const mod: {
    default?: { tools?: { id: string; kind?: string; component?: () => Promise<unknown> }[]; manifest?: unknown };
    toolComponent?: (spec: unknown) => unknown;
    createApp?: (root: { render: () => unknown }) => { mount(el: Element): { unmount(): void } };
    h?: (c: unknown, props: Record<string, unknown>) => unknown;
  };
  export default mod;
  export const toolComponent: (spec: unknown) => unknown;
  export const createApp: (root: { render: () => unknown }) => { mount(el: Element): { unmount(): void } };
  export const h: (c: unknown, props: Record<string, unknown>) => unknown;
}
