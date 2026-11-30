import { Menu } from "@base-ui/react/menu";
import { useEffect, useState } from "react";
import { INTEGRATIONS } from "../../shared/agents";
import { type MessageKey, t } from "../../shared/i18n";
import { api, type BatchView, type TaskView } from "../../shared/ipc";
import { AgentIcon } from "../../shared/ui/AgentIcon";
import { Button } from "../../shared/ui/Button";
import { Tooltip } from "../../shared/ui/Tooltip";
import { formatElapsed, useNow } from "../../shared/useNow";
import { MENU_ITEM } from "../agents/HandoffMenu";
import { detail, type Ring, resetsAt, retryIndex, ringOf, sentence } from "./crew";
import { CleanUpButton } from "./TaskBoard";
import { useTasks } from "./tasks";

const FINISHED = ["done", "failed", "closed"];
const RING: Record<Ring, string> = {
  starting: "border-fg-subtle",
  working: "border-primary",
  needsYou: "border-warning",
  done: "border-success",
  failed: "border-danger",
};

const agentName = (id: string) => INTEGRATIONS.find((a) => a.id === id)?.name ?? id;

function statusLabel(task: TaskView): string {
  const ring = ringOf(task);
  const key: MessageKey = {
    starting: "crewStarting",
    working: task.status === "checking" ? "taskChecking" : "crewWorking",
    needsYou: "crewNeedsYou",
    done: "done",
    failed: task.status === "closed" ? "taskClosed" : "taskFailed",
  }[ring] as MessageKey;
  return t(key);
}

/** The crew of each batch: who works on what, who needs an answer, and what was said. */
export function CrewTab() {
  const batches = useTasks((s) => s.batches);
  const now = useNow(10_000);
  if (batches.length === 0) {
    return <p className="p-4 text-fg-muted text-sm leading-relaxed">{t("crewEmpty")}</p>;
  }
  return (
    <div className="flex flex-col gap-6 p-3">
      {[...batches].reverse().map((batch) => (
        <BatchSection key={batch.id} batch={batch} now={now} />
      ))}
    </div>
  );
}

function BatchSection({ batch, now }: { batch: BatchView; now: number }) {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const finished = batch.tasks.filter((task) => FINISHED.includes(task.status)).length;
  const asking = batch.tasks.filter((task) => task.question !== null);
  const title = `crew-${batch.id}`;

  const review = () => {
    setPending(true);
    setError(null);
    api
      .tasksReview(batch.id)
      .catch((err) => setError(String(err)))
      .finally(() => setPending(false));
  };

  return (
    <section aria-labelledby={title} className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
        <h3 id={title} className="flex min-w-0 items-center gap-1.5 text-fg text-sm">
          <span className="truncate">{t("tasksBatch", { batch: batch.id })}</span>
          <span className="text-fg-subtle tabular-nums">
            {finished}/{batch.tasks.length}
          </span>
        </h3>
        <div className="ml-auto flex items-center gap-1 text-xs">
          <Tooltip label={t("crewReviewHint")}>
            <button
              type="button"
              onClick={review}
              disabled={pending || !batch.tasks.some((task) => task.status === "done")}
              className="h-6 rounded-md px-1.5 text-fg-subtle transition-colors hover:bg-hover hover:text-fg disabled:pointer-events-none disabled:opacity-40"
            >
              {t("crewReview")}
            </button>
          </Tooltip>
          <CleanUpButton batch={batch.id} allFinished={finished === batch.tasks.length} />
        </div>
      </div>
      {error && (
        <p role="alert" className="whitespace-pre-wrap text-danger text-xs">
          {error}
        </p>
      )}
      <ul className="flex flex-wrap gap-2">
        {batch.tasks.map((task) => (
          <li key={task.id}>
            <Strip task={task} />
          </li>
        ))}
      </ul>
      {batch.held && (
        <p role="status" className="text-fg-muted text-xs">
          {t("crewHeld")}
        </p>
      )}
      {asking.length > 0 && (
        <div aria-live="polite" className="flex flex-col gap-2">
          <h4 className="text-fg-subtle text-xs">{t("crewNeedsYou")}</h4>
          {asking.map((task) => (
            <Question key={task.id} task={task} />
          ))}
        </div>
      )}
      {batch.events.length > 0 && (
        <div className="flex flex-col gap-2">
          <h4 className="text-fg-subtle text-xs">{t("crewActivity")}</h4>
          <Thread batch={batch} now={now} />
        </div>
      )}
    </section>
  );
}

function Strip({ task }: { task: TaskView }) {
  const label = `${agentName(task.kind)}, ${task.title}, ${statusLabel(task)}`;
  return (
    <Tooltip label={label}>
      <button
        type="button"
        aria-label={label}
        disabled={task.pane === null}
        onClick={() => task.pane !== null && void api.paneFocus(task.pane)}
        className={`grid size-8 place-items-center rounded-full border-2 transition-colors hover:bg-hover disabled:cursor-default ${RING[ringOf(task)]}`}
      >
        <AgentIcon agent={task.kind} className="size-4" />
      </button>
    </Tooltip>
  );
}

function Question({ task }: { task: TaskView }) {
  const [text, setText] = useState("");
  const [sending, setSending] = useState(false);
  const [sent, setSent] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const submit = () => {
    if (sending || text.trim() === "") return;
    setSending(true);
    setError(null);
    api
      .taskReply(task.id, text)
      .then(() => {
        setText("");
        setSent(true);
      })
      .catch((err) => setError(String(err)))
      .finally(() => setSending(false));
  };

  return (
    <div className="flex flex-col gap-2 border-primary border-l-2 pl-3">
      <div className="flex min-w-0 items-center gap-2 text-body text-fg">
        <AgentIcon agent={task.kind} className="size-4" />
        <span className="shrink-0">{agentName(task.kind)}</span>
        <span className="truncate text-fg-muted">{task.title}</span>
      </div>
      <blockquote className="whitespace-pre-wrap text-body text-fg-muted">
        {task.question}
      </blockquote>
      <form
        className="flex flex-col items-start gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          submit();
        }}
      >
        <label className="sr-only" htmlFor={`reply-${task.id}`}>
          {t("crewReplyLabel", { task: task.title })}
        </label>
        <textarea
          id={`reply-${task.id}`}
          rows={2}
          value={text}
          disabled={sending}
          onChange={(e) => {
            setText(e.target.value);
            setSent(false);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
              e.preventDefault();
              submit();
            }
          }}
          className="field-sizing-content max-h-32 w-full resize-none rounded-md border border-line bg-transparent px-2 py-1 text-body text-fg disabled:opacity-50"
        />
        <Button type="submit" size="sm" disabled={sending || text.trim() === ""}>
          {t("crewReply")}
        </Button>
        {sent && (
          <p
            role="status"
            className="text-fg-muted text-xs transition-opacity duration-(--motion-duration) starting:opacity-0"
          >
            {t("crewReplySent")}
          </p>
        )}
        {error && (
          <p role="alert" className="whitespace-pre-wrap text-danger text-xs">
            {error}
          </p>
        )}
      </form>
    </div>
  );
}

/** A thin line with each speaker's icon as its node: different brands talking, in order. */
function Thread({ batch, now }: { batch: BatchView; now: number }) {
  const retries = new Map<number, TaskView>();
  for (const task of batch.tasks) {
    const at = retryIndex(batch.events, task);
    if (at >= 0) retries.set(at, task);
  }
  return (
    <ol>
      {batch.events.map((event, i) => {
        const { key, vars } = sentence(event, batch.tasks, agentName);
        const reset = resetsAt(event);
        const extra = reset
          ? t("crewResetsAt", {
              time: reset.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }),
            })
          : detail(event);
        const retry = retries.get(i);
        return (
          <li
            // biome-ignore lint/suspicious/noArrayIndexKey: the thread is append-only
            key={i}
            className="relative ml-2.5 border-line border-l pb-3 pl-4 last:border-transparent last:pb-0"
          >
            <span className="absolute top-0 -left-2.5 grid size-5 place-items-center bg-pane">
              {event.agent ? (
                <AgentIcon agent={event.agent} className="size-3.5" />
              ) : (
                <span aria-hidden className="size-1.5 rounded-full bg-fg-subtle" />
              )}
            </span>
            <div className="flex items-start justify-between gap-2">
              <p className="min-w-0 text-body text-fg-muted">{t(key, vars)}</p>
              <time
                dateTime={new Date(event.at).toISOString()}
                className="shrink-0 text-2xs text-fg-subtle tabular-nums"
              >
                {formatElapsed(now - event.at)}
              </time>
            </div>
            {extra && (
              <p className="line-clamp-3 whitespace-pre-wrap text-fg-subtle text-xs">{extra}</p>
            )}
            {retry && <RetryMenu task={retry} />}
          </li>
        );
      })}
    </ol>
  );
}

function RetryMenu({ task }: { task: TaskView }) {
  const [installed, setInstalled] = useState<[string, string][]>([]);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    api.agentsInstalled().then(setInstalled, () => setInstalled([]));
  }, []);
  const retry = (kind: string | null) => {
    setError(null);
    api.tasksRetry(task.id, kind).catch((err) => setError(String(err)));
  };
  return (
    <div className="pt-1">
      <Menu.Root>
        <Menu.Trigger className="h-6 rounded-md px-1.5 text-fg-muted text-xs transition-colors hover:bg-hover hover:text-fg data-popup-open:bg-hover">
          {t("crewRetry")}
        </Menu.Trigger>
        <Menu.Portal>
          <Menu.Positioner sideOffset={4} align="start" className="z-50">
            <Menu.Popup className="glass min-w-52 rounded-lg border border-line p-1 shadow-black/40 shadow-xl outline-none">
              <Menu.Item className={MENU_ITEM} onClick={() => retry(null)}>
                {t("crewRetryAuto")}
              </Menu.Item>
              {installed
                .filter(([id]) => id !== task.kind)
                .map(([id, name]) => (
                  <Menu.Item key={id} className={MENU_ITEM} onClick={() => retry(id)}>
                    <AgentIcon agent={id} className="size-4" />
                    {name}
                  </Menu.Item>
                ))}
            </Menu.Popup>
          </Menu.Positioner>
        </Menu.Portal>
      </Menu.Root>
      {error && (
        <p role="alert" className="whitespace-pre-wrap text-danger text-xs">
          {error}
        </p>
      )}
    </div>
  );
}
