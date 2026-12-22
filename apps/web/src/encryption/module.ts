import type * as VaultModule from "@wasm/vault";
import { refusal } from "@web/api/client";

type Module = typeof VaultModule;

/** `packages/vault`, which only messages need. */
export async function loadModule(): Promise<Module> {
  const module = await import("@wasm/vault");
  await module.default();
  return module;
}

/** The module explains its failures in words for people, with a code as the name. */
export function attempt<T>(task: () => T): T {
  try {
    return task();
  } catch (error) {
    if (error instanceof Error && /^[A-Z_]+$/.test(error.name)) {
      throw refusal(error.message, error.name);
    }
    throw error;
  }
}
