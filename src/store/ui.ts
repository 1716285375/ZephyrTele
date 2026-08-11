import { create } from "zustand";
import type { ResourceKind } from "../types";

export type Page = "overview" | "groups" | "downloads" | "tasks" | "settings";

interface UiState {
  page: Page;
  selectedGroupId: number | null;
  resourceKind: ResourceKind | "all";
  setPage: (page: Page) => void;
  selectGroup: (groupId: number) => void;
  setResourceKind: (kind: ResourceKind | "all") => void;
}

export const useUiStore = create<UiState>((set) => ({
  page: "overview",
  selectedGroupId: null,
  resourceKind: "all",
  setPage: (page) => set({ page }),
  selectGroup: (selectedGroupId) => set({ selectedGroupId, page: "groups" }),
  setResourceKind: (resourceKind) => set({ resourceKind })
}));
