// Typed bridge to the Rust backend (see src-tauri/src/commands.rs).
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type ProfileKind = "volume" | "brightness" | "lightSwitch" | "fanMode";

export type DisplayStyle =
  | { type: "arc" }
  | { type: "segments"; count: number; index: number }
  | { type: "toggle"; on: boolean };

export interface DisplayModel {
  icon: string;
  accent: string;
  valueText: string;
  unit: string;
  caption: string;
  fraction: number;
  style: DisplayStyle;
}

export interface ProfileView {
  id: number;
  name: string;
  kind: ProfileKind;
  display: DisplayModel;
}

export interface Snapshot {
  connected: boolean;
  activeProfileId: number | null;
  profiles: ProfileView[];
  knob: { current: number; target: number; lockPoints: number[] };
  mock: { pluggedIn: boolean; profileUpdates: number };
}

export interface KindInfo {
  kind: ProfileKind;
  defaultName: string;
  description: string;
}

export const STATE_EVENT = "knob://state";

export const api = {
  getState: () => invoke<Snapshot>("get_state"),
  listProfileKinds: () => invoke<KindInfo[]>("list_profile_kinds"),
  activateProfile: (id: number) => invoke<void>("activate_profile", { id }),
  deactivateProfile: () => invoke<void>("deactivate_profile"),
  createProfile: (kind: ProfileKind, name?: string) => invoke<number>("create_profile", { kind, name }),
  renameProfile: (id: number, name: string) => invoke<void>("rename_profile", { id, name }),
  deleteProfile: (id: number) => invoke<void>("delete_profile", { id }),
  onState: (cb: (s: Snapshot) => void): Promise<UnlistenFn> =>
    listen<Snapshot>(STATE_EVENT, (e) => cb(e.payload)),

  // Simulator controls
  mockTurn: (delta: number) => invoke<void>("mock_turn", { delta }),
  mockSetPluggedIn: (pluggedIn: boolean) => invoke<void>("mock_set_plugged_in", { pluggedIn }),
  mockExternalChange: (steps: number) => invoke<void>("mock_external_change", { steps }),
};
