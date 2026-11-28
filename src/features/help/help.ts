import { create } from "zustand";

export const useHelp = create<{ open: boolean; chapter: number }>(() => ({
  open: false,
  chapter: 0,
}));

/** Opens the help, at the first chapter unless another is given. */
export const openHelp = (chapter = 0) => useHelp.setState({ open: true, chapter });
