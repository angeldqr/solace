import type { MessageKey } from "../../shared/i18n";
import type { CrewEvent, CrewEventKind, TaskView } from "../../shared/ipc";

export type Ring = "starting" | "working" | "needsYou" | "done" | "failed";

/** A task waits on the user when its worker asked something or its agent is blocked. */
export const needsYou = (task: TaskView) => task.question !== null || task.agentState === "blocked";

export function ringOf(task: TaskView): Ring {
  switch (task.status) {
    case "done":
      return "done";
    case "failed":
    case "closed":
      return "failed";
    case "starting":
      return "starting";
    default:
      return needsYou(task) ? "needsYou" : "working";
  }
}

const EVENT_KEY = {
  started: "crewEvStarted",
  checking: "crewEvChecking",
  checksFailed: "crewEvChecksFailed",
  done: "crewEvDone",
  failed: "crewEvFailed",
  closed: "crewEvClosed",
  leadGone: "crewEvLeadGone",
  asked: "crewEvAsked",
  replied: "crewEvReplied",
  limit: "crewEvLimit",
  retried: "crewEvRetried",
  review: "crewEvReview",
} satisfies Record<CrewEventKind, MessageKey>;

/** The i18n key and variables of an event's sentence; `name` maps an agent id to its display name. */
export function sentence(
  event: CrewEvent,
  tasks: TaskView[],
  name: (agent: string) => string,
): { key: MessageKey; vars: Record<string, string> } {
  const title = tasks.find((task) => task.id === event.task)?.title ?? event.task ?? "";
  return {
    key: EVENT_KEY[event.kind],
    vars: { agent: event.agent ? name(event.agent) : "", task: title },
  };
}

/** The extra line under a sentence; retried/review carry ids and limit a reset time, not prose. */
export function detail(event: CrewEvent) {
  return ["retried", "review", "limit"].includes(event.kind) ? null : event.text;
}

/** When a limit event's window resets, from its text (unix seconds); null when unknown. */
export function resetsAt(event: CrewEvent): Date | null {
  const secs = event.kind === "limit" ? Number(event.text) : Number.NaN;
  return Number.isFinite(secs) && secs > 0 ? new Date(secs * 1000) : null;
}

/** Index of the event that offers "Retry with…": the task's latest failed/closed/limit one. */
export function retryIndex(events: CrewEvent[], task: TaskView) {
  if (!["failed", "closed"].includes(task.status) && !task.limited) return -1;
  let i = events.length;
  while (
    --i >= 0 &&
    !(events[i].task === task.id && ["failed", "closed", "limit"].includes(events[i].kind))
  );
  return i;
}

export const openQuestions = (batches: { tasks: TaskView[] }[]) =>
  batches.reduce((n, b) => n + b.tasks.filter((task) => task.question !== null).length, 0);
