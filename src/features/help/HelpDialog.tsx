import { Dialog } from "@base-ui/react/dialog";
import { BookOpen, X } from "lucide-react";
import { locale, t } from "../../shared/i18n";
import { current } from "../../shared/session";
import MarkdownView from "../files/MarkdownView";
import { focusTerminal } from "../terminals/registry";
import { useHelp } from "./help";

const files = {
  es: import.meta.glob<string>("./content/es/*.md", {
    query: "?raw",
    import: "default",
    eager: true,
  }),
  en: import.meta.glob<string>("./content/en/*.md", {
    query: "?raw",
    import: "default",
    eager: true,
  }),
};

/** Chapters in file-name order; the title is the first heading. */
const CHAPTERS = Object.entries(locale === "es" ? files.es : files.en)
  .sort(([a], [b]) => a.localeCompare(b))
  .map(([, text]) => ({ title: (/^# (.+)$/m.exec(text)?.[1] ?? "").replaceAll("`", ""), text }));

export function HelpDialog() {
  const { open, chapter } = useHelp();
  const page = CHAPTERS[chapter] ?? CHAPTERS[0];
  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && close()}>
      <Dialog.Portal>
        <Dialog.Backdrop className="backdrop-dim fixed inset-0 z-50 transition-opacity duration-(--motion-duration) data-ending-style:opacity-0 data-starting-style:opacity-0" />
        <Dialog.Popup className="glass light:bg-surface fixed top-1/2 left-1/2 z-50 flex h-[min(720px,88vh)] w-[min(1040px,94vw)] -translate-x-1/2 -translate-y-1/2 overflow-hidden rounded-2xl border border-line shadow-2xl shadow-black/50 outline-none transition-[opacity,scale] duration-(--motion-duration) ease-(--ease-drawer) data-ending-style:scale-[0.98] data-starting-style:scale-[0.98] data-ending-style:opacity-0 data-starting-style:opacity-0">
          <nav
            aria-label={t("help")}
            className="flex w-60 shrink-0 flex-col gap-0.5 overflow-y-auto border-line border-r p-3"
          >
            <div className="flex items-center gap-2 px-2.5 pb-3 font-medium text-fg text-sm">
              <BookOpen aria-hidden className="size-4 text-primary" />
              {t("help")}
            </div>
            {CHAPTERS.map((c, i) => (
              <button
                key={c.title}
                type="button"
                aria-current={i === chapter ? "page" : undefined}
                onClick={() => useHelp.setState({ chapter: i })}
                className={`flex min-h-8 w-full items-center gap-2.5 rounded-lg px-2.5 py-1 text-left text-body transition-colors duration-150 ${
                  i === chapter
                    ? "bg-selected font-medium text-fg"
                    : "text-fg-muted hover:bg-hover hover:text-fg"
                }`}
              >
                <span className="w-4 shrink-0 text-fg-subtle text-xs tabular-nums">{i + 1}</span>
                {c.title}
              </button>
            ))}
          </nav>
          <div className="flex min-w-0 flex-1 flex-col">
            <header className="flex h-12 shrink-0 items-center gap-2 border-line border-b pr-3 pl-5">
              <Dialog.Title className="text-sm">
                <span className="text-fg-muted">{t("help")}</span>
                <span aria-hidden className="px-1.5 text-fg-subtle">
                  /
                </span>
                <span className="font-medium text-fg">{page.title}</span>
              </Dialog.Title>
              <Dialog.Close
                aria-label={t("close")}
                className="ml-auto grid size-8 place-items-center rounded-lg text-fg-muted transition-colors duration-150 hover:bg-hover hover:text-fg"
              >
                <X aria-hidden className="size-4" />
              </Dialog.Close>
            </header>
            <div className="flex min-h-0 flex-1 flex-col">
              <MarkdownView key={chapter} text={page.text} />
            </div>
            <footer className="flex h-12 shrink-0 items-center justify-between border-line border-t px-5 text-sm">
              <button
                type="button"
                disabled={chapter === 0}
                onClick={() => useHelp.setState({ chapter: chapter - 1 })}
                className="text-fg-muted hover:text-fg disabled:invisible"
              >
                ← {CHAPTERS[chapter - 1]?.title}
              </button>
              <button
                type="button"
                disabled={chapter >= CHAPTERS.length - 1}
                onClick={() => useHelp.setState({ chapter: chapter + 1 })}
                className="text-fg-muted hover:text-fg disabled:invisible"
              >
                {CHAPTERS[chapter + 1]?.title} →
              </button>
            </footer>
          </div>
        </Dialog.Popup>
      </Dialog.Portal>
    </Dialog.Root>
  );
}

function close() {
  useHelp.setState({ open: false });
  focusTerminal(current().pane);
}
