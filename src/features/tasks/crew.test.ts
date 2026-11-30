import { expect, it } from "vitest";
import type { CrewEvent, TaskView } from "../../shared/ipc";
import { detail, needsYou, openQuestions, resetsAt, retryIndex, ringOf, sentence } from "./crew";

const task = (over: Partial<TaskView> = {}): TaskView => ({
  id: "t1",
  title: "Fix login",
  kind: "codex",
  pane: 1,
  branch: null,
  worktree: null,
  base: null,
  status: "running",
  agentState: "working",
  summary: null,
  error: null,
  since: 0,
  checks: null,
  conflicts: [],
  question: null,
  attempt: 1,
  limited: false,
  ...over,
});
const event = (over: Partial<CrewEvent> = {}): CrewEvent => ({
  at: 0,
  task: "t1",
  agent: "codex",
  kind: "started",
  text: null,
  ...over,
});

it("colours the ring by the task's state", () => {
  expect(ringOf(task())).toBe("working");
  expect(ringOf(task({ status: "checking" }))).toBe("working");
  expect(ringOf(task({ question: "which db?" }))).toBe("needsYou");
  expect(ringOf(task({ agentState: "blocked" }))).toBe("needsYou");
  expect(ringOf(task({ status: "starting" }))).toBe("starting");
  expect(ringOf(task({ status: "done" }))).toBe("done");
  expect(ringOf(task({ status: "closed" }))).toBe("failed");
  expect(needsYou(task({ status: "done", question: "x" }))).toBe(true);
});

it("builds the sentence key and variables of an event", () => {
  const s = sentence(event({ kind: "asked" }), [task()], (id) => id.toUpperCase());
  expect(s).toEqual({ key: "crewEvAsked", vars: { agent: "CODEX", task: "Fix login" } });
  expect(sentence(event({ kind: "leadGone", agent: null, task: null }), [], String).vars).toEqual({
    agent: "",
    task: "",
  });
});

it("shows event text except for ids", () => {
  expect(detail(event({ kind: "asked", text: "which db?" }))).toBe("which db?");
  expect(detail(event({ kind: "retried", text: "claude" }))).toBeNull();
});

it("offers the retry on the latest failure of a failed or limited task only", () => {
  const events = [
    event({ kind: "failed" }),
    event({ kind: "done", task: "t2" }),
    event({ kind: "limit" }),
  ];
  expect(retryIndex(events, task({ status: "failed" }))).toBe(2);
  expect(retryIndex(events, task({ limited: true }))).toBe(2);
  expect(retryIndex(events, task())).toBe(-1);
  expect(retryIndex([], task({ status: "closed" }))).toBe(-1);
});

it("counts open questions across batches", () => {
  const batches = [
    { tasks: [task({ question: "a" }), task()] },
    { tasks: [task({ question: "b" })] },
  ];
  expect(openQuestions(batches)).toBe(2);
});

it("reads a limit event's reset time and keeps it out of the detail line", () => {
  const limit = event({ kind: "limit", text: "1700000000" });
  expect(resetsAt(limit)?.getTime()).toBe(1_700_000_000_000);
  expect(detail(limit)).toBeNull();
  expect(resetsAt(event({ kind: "limit", text: null }))).toBeNull();
  expect(resetsAt(event({ kind: "asked", text: "123" }))).toBeNull();
});
